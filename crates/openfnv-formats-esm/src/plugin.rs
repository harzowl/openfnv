use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

use crate::bytes::{cstring, f32_le, read_file, signature, slice, u16_le, u32_le};
use crate::compression::record_data;
use crate::error::{EsmError, Result};
use crate::form_id::{FormId, LoadOrder, ResolvedFormId};
use crate::group::{Group, GroupKind, GroupLabel};
use crate::signature::{RecordFlags, Signature};
use crate::subrecord::{Subrecord, Subrecords};

/// The common header length for records and groups.
const HEADER_SIZE: usize = 24;

/// Maximum group nesting.
const MAX_GROUP_DEPTH: usize = 32;

/// Metadata from the `TES4` header record.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginHeader {
    /// The header record flags.
    pub flags: RecordFlags,

    /// The `HEDR` version.
    pub version: f32,

    /// The record and group count from `HEDR`.
    pub record_count: u32,

    /// The next free object ID from `HEDR`.
    pub next_object_id: u32,

    /// The header record's revision value.
    pub revision: u32,

    /// The header record's form version.
    pub form_version: u16,

    /// The header record's trailing unknown value.
    pub unknown: u16,

    /// The optional `CNAM` author.
    pub author: Option<String>,

    /// The optional `SNAM` description.
    pub description: Option<String>,

    /// The ordered `MAST` filenames.
    pub masters: Vec<String>,
}

impl PluginHeader {
    /// Returns whether the file is marked as a master.
    #[must_use]
    pub const fn is_master(&self) -> bool {
        self.flags.is_master()
    }
}

/// One indexed record header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordInfo {
    /// The record signature.
    pub signature: Signature,

    /// The file-local FormID.
    pub form_id: FormId,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The revision value.
    pub revision: u32,

    /// The form version.
    pub form_version: u16,

    /// The trailing per-record unknown value.
    pub unknown: u16,

    /// Byte offset of the record header.
    pub offset: usize,

    /// Byte offset of the record data.
    pub data_offset: usize,

    /// The stored data size, including any compression prefix.
    pub data_size: u32,

    /// Index of the enclosing group, or `None` at top level.
    pub group: Option<usize>,
}

/// The private index built in one pass over the file.
#[derive(Default)]
struct Index {
    groups: Vec<Group>,
    records: Vec<RecordInfo>,
    by_form_id: HashMap<FormId, usize>,
}

/// An open plugin: its bytes and a private index of groups and records.
pub struct Plugin {
    name: String,
    bytes: Vec<u8>,
    header: PluginHeader,
    groups: Vec<Group>,
    records: Vec<RecordInfo>,
    by_form_id: HashMap<FormId, usize>,
}

impl Plugin {
    /// Opens a plugin from a file path.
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

    /// Opens a plugin from a filename and its bytes.
    ///
    /// The filename is metadata for the load order; the bytes are the only
    /// source of records. The reader owns the bytes and builds its index once.
    pub fn from_bytes(name: impl Into<String>, bytes: Vec<u8>) -> Result<Self> {
        let (header, header_end) = parse_header(&bytes)?;
        let mut index = Index::default();

        index_range(&bytes, header_end, bytes.len(), None, 0, &mut index)?;

        Ok(Self {
            name: name.into(),
            bytes,
            header,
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

    /// Returns the parsed `TES4` header.
    #[must_use]
    pub const fn header(&self) -> &PluginHeader {
        &self.header
    }

    /// Returns the indexed groups in file order.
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
    pub fn subrecords(&self, info: &RecordInfo) -> Result<Vec<Subrecord>> {
        let data = self.record_data(info)?;
        let mut cursor = Subrecords::new(&data, info.data_offset);
        let mut out = Vec::new();

        while let Some(subrecord) = cursor.next()? {
            out.push(subrecord);
        }

        Ok(out)
    }

    /// Maps a file-local FormID into the load order.
    pub fn resolve(&self, load_order: &LoadOrder, form_id: FormId) -> Result<ResolvedFormId> {
        load_order.resolve(&self.name, &self.header.masters, form_id)
    }

    /// Returns the stored data slice for an indexed record.
    fn stored_data(&self, info: &RecordInfo) -> Result<&[u8]> {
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

        self.bytes
            .get(info.data_offset..end)
            .ok_or(EsmError::RecordOverrun {
                offset: info.offset,
                size: info.data_size,
            })
    }
}

/// Parses the first `TES4` record and returns the header and the index start.
fn parse_header(bytes: &[u8]) -> Result<(PluginHeader, usize)> {
    let signature = signature(bytes, 0)?;

    if signature != Signature::TES4 {
        return Err(EsmError::MissingHeader { signature });
    }

    let size = u32_le(bytes, 4)?;
    let flags = RecordFlags::from_raw(u32_le(bytes, 8)?);

    if flags.is_compressed() {
        return Err(EsmError::CompressedHeader);
    }

    if flags.is_localized() {
        return Err(EsmError::LocalizedUnsupported);
    }

    let data_len =
        usize::try_from(size).map_err(|_| EsmError::RecordOverrun { offset: 0, size })?;
    let header_end = HEADER_SIZE
        .checked_add(data_len)
        .ok_or(EsmError::RecordOverrun { offset: 0, size })?;

    if header_end > bytes.len() {
        return Err(EsmError::RecordOverrun { offset: 0, size });
    }

    let fields = header_subrecords(bytes, data_len)?;

    Ok((
        PluginHeader {
            flags,
            version: fields.version,
            record_count: fields.record_count,
            next_object_id: fields.next_object_id,
            revision: u32_le(bytes, 16)?,
            form_version: u16_le(bytes, 20)?,
            unknown: u16_le(bytes, 22)?,
            author: fields.author,
            description: fields.description,
            masters: fields.masters,
        },
        header_end,
    ))
}

/// The subrecord fields collected from the `TES4` record.
struct HeaderFields {
    /// `HEDR` version.
    version: f32,

    /// `HEDR` record count.
    record_count: u32,

    /// `HEDR` next object ID.
    next_object_id: u32,

    /// Optional `CNAM` author.
    author: Option<String>,

    /// Optional `SNAM` description.
    description: Option<String>,

    /// Ordered `MAST` filenames.
    masters: Vec<String>,
}

/// Reads the `TES4` subrecords into [`HeaderFields`].
fn header_subrecords(bytes: &[u8], data_len: usize) -> Result<HeaderFields> {
    let data = slice(bytes, HEADER_SIZE, data_len)?;
    let mut cursor = Subrecords::new(data, HEADER_SIZE);
    let mut fields = HeaderFields {
        version: 0.0,
        record_count: 0,
        next_object_id: 0,
        author: None,
        description: None,
        masters: Vec::new(),
    };
    let mut hedr = None;

    while let Some(subrecord) = cursor.next()? {
        match subrecord.signature() {
            Signature::HEDR => {
                let data = subrecord.data();

                hedr = Some((f32_le(data, 0)?, u32_le(data, 4)?, u32_le(data, 8)?));
            }
            Signature::MAST => {
                fields.masters.push(cstring(subrecord.data(), 0)?.0);
            }
            Signature::CNAM => {
                fields.author = Some(cstring(subrecord.data(), 0)?.0);
            }
            Signature::SNAM => {
                fields.description = Some(cstring(subrecord.data(), 0)?.0);
            }
            _ => {}
        }
    }

    let (version, record_count, next_object_id) = hedr.ok_or(EsmError::MissingHedr)?;

    fields.version = version;
    fields.record_count = record_count;
    fields.next_object_id = next_object_id;

    Ok(fields)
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
