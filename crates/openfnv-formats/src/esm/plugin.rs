//! The plugin file, its header, and its record index.

use std::collections::HashMap;

use crate::FormId;

use super::bytes;
use super::compression::record_data;
use super::error::{FormatError, Result};
use super::game_string::GameString;
use super::group::{Group, GroupKind, GroupLabel};
use super::records::{self, FieldSet, Record};
use super::signature::{RecordFlags, Signature};

/// The common header length for records and groups.
const HEADER_SIZE: usize = 24;

/// The data-size field, shared by records and groups.
const SIZE_OFFSET: usize = 4;

/// The flags field in a record header.
const FLAGS_OFFSET: usize = 8;

/// The FormID field in a record header.
const FORM_ID_OFFSET: usize = 12;

/// The revision field in a record header.
const REVISION_OFFSET: usize = 16;

/// The form-version field in a record header.
const FORM_VERSION_OFFSET: usize = 20;

/// The trailing unknown field in a record header.
const UNKNOWN_OFFSET: usize = 22;

/// The label field in a group header.
const GROUP_LABEL_OFFSET: usize = 8;

/// The type field in a group header.
const GROUP_KIND_OFFSET: usize = 12;

/// Maximum group nesting.
const MAX_GROUP_DEPTH: usize = 32;

/// The newest plugin version the reader accepts.
const MAX_PLUGIN_VERSION: f32 = 1.34;

/// The version field in `HEDR`.
const HEDR_VERSION_OFFSET: usize = 0;

/// The record-count field in `HEDR`.
const HEDR_RECORD_COUNT_OFFSET: usize = 4;

/// The next-object-ID field in `HEDR`.
const HEDR_NEXT_OBJECT_ID_OFFSET: usize = 8;

/// Metadata from the `TES4` header record.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginHeader {
    /// The file flags, which are the header record's flags.
    pub flags: RecordFlags,

    /// The `HEDR` version.
    pub version: f32,

    /// The record and group count from `HEDR`.
    pub record_count: u32,

    /// The next free object ID from `HEDR`.
    pub next_object_id: u32,

    /// The optional `CNAM` author.
    pub author: Option<GameString>,

    /// The optional `SNAM` description.
    pub description: Option<GameString>,

    /// The ordered `MAST` filenames.
    pub masters: Vec<GameString>,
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
#[derive(Debug)]
pub struct Plugin {
    name: String,
    bytes: Vec<u8>,
    header: PluginHeader,
    groups: Vec<Group>,
    records: Vec<RecordInfo>,
    by_form_id: HashMap<FormId, usize>,
}

impl Plugin {
    /// Opens a plugin from its filename and bytes.
    ///
    /// The filename is metadata for the load order; the bytes are the only
    /// source of records. The reader owns the bytes and builds its index once.
    pub fn open(name: impl Into<String>, bytes: Vec<u8>) -> Result<Self> {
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
    ///
    /// Callers that walk a cell's group path use [`RecordInfo::group`] with
    /// [`Plugin::groups`] to keep only the records under a given group.
    #[must_use]
    pub fn records(&self) -> &[RecordInfo] {
        &self.records
    }

    /// Returns the header metadata for a FormID.
    #[must_use]
    pub fn record_info(&self, form_id: FormId) -> Option<RecordInfo> {
        self.position(form_id).map(|index| self.records[index])
    }

    /// Parses a record by its file-local FormID.
    ///
    /// Returns `None` when the FormID is absent or its signature is outside the
    /// slice's typed set. Unknown records are skipped during indexing too.
    pub fn record(&self, form_id: FormId) -> Result<Option<Record>> {
        let Some(info) = self.record_info(form_id) else {
            return Ok(None);
        };
        let stored = self.stored_data(&info)?;
        let data = record_data(stored, info.flags.is_compressed(), info.offset)?;
        let fields = FieldSet::parse(&data, info.data_offset)?;

        records::parse(info.signature, info.form_id, info.flags, fields)
    }

    /// Looks up an index position by FormID.
    fn position(&self, form_id: FormId) -> Option<usize> {
        self.by_form_id.get(&form_id).copied()
    }

    /// Returns the stored data slice for an indexed record.
    fn stored_data(&self, info: &RecordInfo) -> Result<&[u8]> {
        let length = usize::try_from(info.data_size).map_err(|_| FormatError::RecordOverrun {
            offset: info.offset,
            size: info.data_size,
        })?;
        let end = info
            .data_offset
            .checked_add(length)
            .ok_or(FormatError::RecordOverrun {
                offset: info.offset,
                size: info.data_size,
            })?;

        self.bytes
            .get(info.data_offset..end)
            .ok_or(FormatError::RecordOverrun {
                offset: info.offset,
                size: info.data_size,
            })
    }
}

/// Parses the first `TES4` record and returns the header and the index start.
fn parse_header(bytes: &[u8]) -> Result<(PluginHeader, usize)> {
    let signature = bytes::signature(bytes, 0)?;

    if signature != Signature::TES4 {
        return Err(FormatError::MissingHeader { signature });
    }

    let flags = RecordFlags::from_raw(bytes::u32_le(bytes, FLAGS_OFFSET)?);

    if flags.is_compressed() {
        return Err(FormatError::CompressedHeader);
    }

    if flags.is_localized() {
        return Err(FormatError::UnsupportedLocalized);
    }

    let size = bytes::u32_le(bytes, SIZE_OFFSET)?;
    let length =
        usize::try_from(size).map_err(|_| FormatError::RecordOverrun { offset: 0, size })?;
    let header_end = HEADER_SIZE
        .checked_add(length)
        .ok_or(FormatError::RecordOverrun { offset: 0, size })?;

    if header_end > bytes.len() {
        return Err(FormatError::RecordOverrun { offset: 0, size });
    }

    let fields = FieldSet::parse(&bytes[HEADER_SIZE..header_end], HEADER_SIZE)?;
    let header = header_from_fields(&fields, flags)?;

    Ok((header, header_end))
}

/// Reads the `HEDR`, text, and master fields.
fn header_from_fields(fields: &FieldSet<'_>, flags: RecordFlags) -> Result<PluginHeader> {
    let hedr = fields
        .first(Signature::HEDR)
        .ok_or(FormatError::MissingHeaderData)?;
    let version = hedr.f32_at(HEDR_VERSION_OFFSET)?;

    if !version.is_finite() || version > MAX_PLUGIN_VERSION {
        return Err(FormatError::UnsupportedVersion { version });
    }

    Ok(PluginHeader {
        flags,
        version,
        record_count: hedr.u32_at(HEDR_RECORD_COUNT_OFFSET)?,
        next_object_id: hedr.u32_at(HEDR_NEXT_OBJECT_ID_OFFSET)?,
        author: fields.string(Signature::CNAM),
        description: fields.string(Signature::SNAM),
        masters: fields
            .all(Signature::MAST)
            .map(|field| field.string())
            .collect(),
    })
}

/// Indexes the records and groups between `start` and `end`.
fn index_range(
    bytes: &[u8],
    start: usize,
    end: usize,
    parent: Option<usize>,
    depth: usize,
    index: &mut Index,
) -> Result<()> {
    let mut offset = start;

    while offset < end {
        let signature = bytes::signature(bytes, offset)?;

        if signature == Signature::GRUP {
            offset = index_group(bytes, offset, end, parent, depth, index)?;
        } else {
            offset = index_record(bytes, offset, end, parent, index)?;
        }
    }

    Ok(())
}

/// Indexes one group and everything below it.
fn index_group(
    bytes: &[u8],
    offset: usize,
    parent_end: usize,
    parent: Option<usize>,
    depth: usize,
    index: &mut Index,
) -> Result<usize> {
    if depth >= MAX_GROUP_DEPTH {
        return Err(FormatError::GroupDepthExceeded {
            offset,
            limit: MAX_GROUP_DEPTH,
        });
    }

    let size = bytes::u32_le(bytes, offset + SIZE_OFFSET)?;

    if size < HEADER_SIZE as u32 {
        return Err(FormatError::GroupTooSmall { offset, size });
    }

    let end = offset
        .checked_add(usize::try_from(size).map_err(|_| FormatError::GroupOverrun { offset, size })?)
        .ok_or(FormatError::GroupOverrun { offset, size })?;

    if end > parent_end {
        return Err(FormatError::GroupOverrun { offset, size });
    }

    let raw_kind = bytes::i32_le(bytes, offset + GROUP_KIND_OFFSET)?;
    let kind = GroupKind::from_raw(raw_kind, offset)?;
    let label = GroupLabel::parse(kind, bytes::u32_le(bytes, offset + GROUP_LABEL_OFFSET)?);
    let group_index = index.groups.len();
    index.groups.push(Group {
        kind,
        label,
        offset,
        size,
        depth,
        parent,
    });

    index_range(
        bytes,
        offset + HEADER_SIZE,
        end,
        Some(group_index),
        depth + 1,
        index,
    )?;

    Ok(end)
}

/// Indexes one record header and returns the next offset.
fn index_record(
    bytes: &[u8],
    offset: usize,
    parent_end: usize,
    parent: Option<usize>,
    index: &mut Index,
) -> Result<usize> {
    let size = bytes::u32_le(bytes, offset + SIZE_OFFSET)?;
    let length = usize::try_from(size).map_err(|_| FormatError::RecordOverrun { offset, size })?;
    let data_offset = offset + HEADER_SIZE;
    let end = data_offset
        .checked_add(length)
        .ok_or(FormatError::RecordOverrun { offset, size })?;

    if end > parent_end {
        return Err(FormatError::RecordOverrun { offset, size });
    }

    let info = RecordInfo {
        signature: bytes::signature(bytes, offset)?,
        form_id: FormId::from_raw(bytes::u32_le(bytes, offset + FORM_ID_OFFSET)?),
        flags: RecordFlags::from_raw(bytes::u32_le(bytes, offset + FLAGS_OFFSET)?),
        revision: bytes::u32_le(bytes, offset + REVISION_OFFSET)?,
        form_version: bytes::u16_le(bytes, offset + FORM_VERSION_OFFSET)?,
        unknown: bytes::u16_le(bytes, offset + UNKNOWN_OFFSET)?,
        offset,
        data_offset,
        data_size: size,
        group: parent,
    };

    let record_index = index.records.len();
    index.records.push(info);
    index.by_form_id.insert(info.form_id, record_index);

    Ok(end)
}
