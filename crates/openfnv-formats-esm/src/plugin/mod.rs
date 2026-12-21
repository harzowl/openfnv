//! The open plugin: indexed records and groups, and record data access.

pub(crate) mod discovery;
pub(crate) mod library;
pub(crate) mod load_order;
mod record_source;
pub(crate) mod set;

pub use record_source::PluginRecordSource;

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use crate::error::{EsmError, Result};
use crate::plugin::load_order::LoadOrder;
use crate::record::bytes::{read_file, signature, u16_le, u32_le};
use crate::record::compression::record_data;
use crate::record::group::{Group, GroupKind, GroupLabel};
use crate::record::header::{HEADER_SIZE, PluginHeader, parse_header};
use crate::record::signature::{RecordFlags, Signature};
use crate::record::subrecord::{Subrecord, Subrecords};
use openfnv_core::{FormId, ResolvedFormId};

/// Maximum group nesting accepted in one plugin tree.
///
/// The reader rejects a group tree deeper than 32 levels with
/// `EsmError::NestingTooDeep` before indexing its children, bounding recursion
/// on a small malformed plugin that nests empty groups repeatedly.
const MAX_GROUP_DEPTH: usize = 32;

/// One indexed record header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordInfo {
    /// Four-character record type such as `REFR` or `CELL`.
    pub signature: Signature,

    /// File-local FormID, not yet mapped through the load order.
    pub form_id: FormId,

    /// Raw flags; compression and deleted bits are exposed through
    /// [`RecordFlags`].
    pub flags: RecordFlags,

    /// Revision word from the record header at offset `0x10`.
    pub revision: u32,

    /// Per-record form version from header offset `0x14`.
    pub form_version: u16,

    /// Trailing header word at offset `0x16`; not interpreted.
    pub unknown: u16,

    /// Byte offset of the record header.
    pub offset: usize,

    /// Absolute file offset where the record data begins.
    ///
    /// This points past the record header and any extended-size subrecord.
    pub data_offset: usize,

    /// The stored data size, including any compression prefix.
    pub data_size: u32,

    /// Index of the enclosing group, or `None` at top level.
    pub group: Option<usize>,
}

/// The private index built in one pass over the file.
#[derive(Default)]
struct Index {
    /// Groups in file order.
    groups: Vec<Group>,

    /// Record headers in file order.
    records: Vec<RecordInfo>,

    /// File-local FormID to record index.
    by_form_id: HashMap<FormId, usize>,
}

/// An open plugin: its bytes and a private index of groups and records.
pub struct Plugin {
    /// Filename used for load-order checks.
    name: String,

    /// Whole plugin file, retained so record data can share byte ranges.
    bytes: Arc<[u8]>,

    /// Header decoded before the groups; reused for FormID resolution.
    header: PluginHeader,

    /// Indexed groups in file order.
    groups: Vec<Group>,

    /// Indexed record headers in file order.
    records: Vec<RecordInfo>,

    /// File-local FormID to record index.
    by_form_id: HashMap<FormId, usize>,
}

impl Plugin {
    /// Uses the file name for load-order checks and keeps the whole file in
    /// memory.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("plugin")
            .to_string();
        let bytes = read_file(path)?;

        Self::from_bytes(name, bytes)
    }

    /// Reads only the `TES4` header record from a plugin file.
    ///
    /// Discovery needs the master flag and master list without keeping the
    /// whole plugin bytes in memory.
    pub fn open_header(path: impl AsRef<Path>) -> Result<PluginHeader> {
        let path = path.as_ref();
        let mut file = std::fs::File::open(path).map_err(|source| EsmError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let file_len = file
            .metadata()
            .map_err(|source| EsmError::Io {
                path: path.to_path_buf(),
                source,
            })?
            .len();
        let mut prefix = [0u8; HEADER_SIZE];
        file.read_exact(&mut prefix)
            .map_err(|source| EsmError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        let data_size = u32_le(&prefix, 4)?;
        let total = HEADER_SIZE
            .checked_add(
                usize::try_from(data_size)
                    .map_err(|_| EsmError::record_overrun_at_start(data_size))?,
            )
            .ok_or(EsmError::record_overrun_at_start(data_size))?;

        let total_len =
            u64::try_from(total).map_err(|_| EsmError::record_overrun_at_start(data_size))?;

        if total_len > file_len {
            return Err(EsmError::record_overrun_at_start(data_size));
        }

        let mut header_bytes = vec![0u8; total];
        header_bytes[..HEADER_SIZE].copy_from_slice(&prefix);
        file.read_exact(&mut header_bytes[HEADER_SIZE..])
            .map_err(|source| EsmError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        let parsed = parse_header(&header_bytes)?;

        Ok(parsed.header)
    }

    /// Opens a plugin from a filename and its bytes.
    ///
    /// The filename is metadata for the load order; the bytes are the only
    /// source of records. The reader owns the bytes and builds its index once.
    pub fn from_bytes(name: impl Into<String>, bytes: Vec<u8>) -> Result<Self> {
        let bytes: Arc<[u8]> = Arc::from(bytes);
        let parsed = parse_header(&bytes)?;
        let mut index = Index::default();

        index_range(&bytes, parsed.body_start, bytes.len(), None, 0, &mut index)?;

        Ok(Self {
            name: name.into(),
            bytes,
            header: parsed.header,
            groups: index.groups,
            records: index.records,
            by_form_id: index.by_form_id,
        })
    }

    /// Returns the plugin filename used for load-order checks.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Header metadata, available without reading any record body.
    #[must_use]
    pub const fn header(&self) -> &PluginHeader {
        &self.header
    }

    /// Indexed groups in file order; parents precede their children.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// Returns every indexed record header in file order.
    #[must_use]
    pub fn records(&self) -> &[RecordInfo] {
        &self.records
    }

    /// Returns the header metadata for a FormID.
    #[must_use]
    pub fn record_info(&self, form_id: FormId) -> Option<RecordInfo> {
        self.by_form_id
            .get(&form_id)
            .and_then(|index| self.records.get(*index))
            .copied()
    }

    /// Returns the stored or decompressed data for one record.
    pub fn record_data(&self, info: &RecordInfo) -> Result<Cow<'_, [u8]>> {
        let stored = self.stored_data(info)?;

        record_data(stored, info.flags.is_compressed(), info.offset)
    }

    /// Returns every subrecord of one record, decompressing it on demand.
    ///
    /// Uncompressed subrecords share ranges in the plugin's own bytes, and a
    /// compressed record shares one decompressed buffer across its subrecords.
    pub fn subrecords(&self, info: &RecordInfo) -> Result<Vec<Subrecord>> {
        if !info.flags.is_compressed() {
            let range = record_range(info)?;
            let _ = self.stored_data(info)?;

            return parse_subrecords_shared(
                Arc::clone(&self.bytes),
                range.start,
                range.end,
                info.data_offset,
            );
        }

        let bytes: Arc<[u8]> = Arc::from(self.record_data(info)?.into_owned());
        let end = bytes.len();

        parse_subrecords_shared(bytes, 0, end, info.data_offset)
    }

    /// Maps a file-local FormID into the load order.
    pub fn resolve(&self, load_order: &LoadOrder, form_id: FormId) -> Result<ResolvedFormId> {
        load_order.resolve(&self.name, &self.header.masters, form_id)
    }

    /// Opens a readable view of one indexed record without retaining plugin bytes.
    ///
    /// The source reads only the record ranges requested through
    /// [`PluginRecordSource::subrecords`], so deferred cell payloads do not
    /// keep the whole plugin file in memory.
    pub fn record_source(path: impl AsRef<Path>) -> Result<PluginRecordSource> {
        PluginRecordSource::open(path.as_ref())
    }

    /// Returns the stored data slice for an indexed record.
    fn stored_data(&self, info: &RecordInfo) -> Result<&[u8]> {
        let range = record_range(info)?;

        self.bytes
            .get(range.start..range.end)
            .ok_or(EsmError::RecordOverrun {
                offset: info.offset,
                size: info.data_size,
            })
    }
}

/// Checked stored byte range for one indexed record.
pub(crate) struct RecordRange {
    /// Absolute file offset of the record's stored data payload.
    pub(crate) start: usize,

    /// Exclusive absolute file offset after the stored data payload.
    pub(crate) end: usize,
}

/// Returns a record's checked stored byte range.
pub(crate) fn record_range(info: &RecordInfo) -> Result<RecordRange> {
    let length = usize::try_from(info.data_size).map_err(|_| EsmError::RecordOverrun {
        offset: info.offset,
        size: info.data_size,
    })?;
    let end = info
        .data_offset
        .checked_add(length)
        .ok_or(EsmError::RecordOverrun {
            offset: info.offset,
            size: info.data_size,
        })?;

    Ok(RecordRange {
        start: info.data_offset,
        end,
    })
}

/// Splits shared record bytes into subrecord views without copying payloads.
///
/// `start` is the offset of the record data inside `bytes`, and `data_offset`
/// is its absolute file offset for error reporting. The returned subrecords
/// hold ranges in `bytes` relative to `start`.
pub(crate) fn parse_subrecords_shared(
    bytes: Arc<[u8]>,
    start: usize,
    end: usize,
    data_offset: usize,
) -> Result<Vec<Subrecord>> {
    let data = bytes.get(start..end).ok_or(EsmError::RecordOverrun {
        offset: data_offset,
        size: 0,
    })?;
    let mut cursor = Subrecords::new(data, data_offset);
    let mut out = Vec::new();

    while let Some(subrecord) = cursor.next()? {
        out.push(Subrecord::from_ref(&bytes, start, &subrecord));
    }

    Ok(out)
}

/// Walks records and groups between `start` and `end`.
fn index_range(
    bytes: &[u8],
    start: usize,
    end: usize,
    parent: Option<usize>,
    depth: usize,
    index: &mut Index,
) -> Result<()> {
    if depth > MAX_GROUP_DEPTH {
        return Err(EsmError::NestingTooDeep { offset: start });
    }

    let mut position = start;

    while position < end {
        let signature = signature(bytes, position)?;

        position = if signature == Signature::GRUP {
            index_group(bytes, position, end, parent, depth, index)?
        } else {
            index_record(bytes, signature, position, end, parent, index)?
        };
    }

    Ok(())
}

/// Indexes one group and its children, returning the next position.
fn index_group(
    bytes: &[u8],
    position: usize,
    end: usize,
    parent: Option<usize>,
    depth: usize,
    index: &mut Index,
) -> Result<usize> {
    let size = u32_le(bytes, position + 4)?;
    let group_end = position
        .checked_add(usize::try_from(size).map_err(|_| EsmError::GroupOverrun {
            offset: position,
            size,
        })?)
        .ok_or(EsmError::GroupOverrun {
            offset: position,
            size,
        })?;

    if group_end > end {
        return Err(EsmError::GroupOverrun {
            offset: position,
            size,
        });
    }

    if size < HEADER_SIZE as u32 {
        return Err(EsmError::GroupTooSmall { offset: position });
    }

    let label = u32_le(bytes, position + 8)?;
    let kind = GroupKind::from_raw(u32_le(bytes, position + 12)? as i32, position)?;
    let group_index = index.groups.len();

    index.groups.push(Group {
        kind,
        label: GroupLabel::parse(kind, label),
        offset: position,
        size,
        depth,
        parent,
    });
    index_range(
        bytes,
        position + HEADER_SIZE,
        group_end,
        Some(group_index),
        depth + 1,
        index,
    )?;

    Ok(group_end)
}

/// Indexes one record, returning the next position.
fn index_record(
    bytes: &[u8],
    signature: Signature,
    position: usize,
    end: usize,
    parent: Option<usize>,
    index: &mut Index,
) -> Result<usize> {
    let size = u32_le(bytes, position + 4)?;
    let data_size = usize::try_from(size).map_err(|_| EsmError::RecordOverrun {
        offset: position,
        size,
    })?;
    let data_offset = position
        .checked_add(HEADER_SIZE)
        .ok_or(EsmError::RecordOverrun {
            offset: position,
            size,
        })?;
    let record_end = data_offset
        .checked_add(data_size)
        .ok_or(EsmError::RecordOverrun {
            offset: position,
            size,
        })?;

    if record_end > end {
        return Err(EsmError::RecordOverrun {
            offset: position,
            size,
        });
    }

    let record = RecordInfo {
        signature,
        form_id: FormId::from_raw(u32_le(bytes, position + 12)?),
        flags: RecordFlags::from_raw(u32_le(bytes, position + 8)?),
        revision: u32_le(bytes, position + 16)?,
        form_version: u16_le(bytes, position + 20)?,
        unknown: u16_le(bytes, position + 22)?,
        offset: position,
        data_offset,
        data_size: size,
        group: parent,
    };
    let record_index = index.records.len();

    index.by_form_id.insert(record.form_id, record_index);
    index.records.push(record);

    Ok(record_end)
}
