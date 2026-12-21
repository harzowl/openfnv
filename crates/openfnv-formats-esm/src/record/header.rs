//! The `TES4` header record and its subrecords.

use std::io::Read;
use std::path::Path;

use crate::error::{EsmError, Result};
use crate::record::bytes::{cstring, f32_le, slice, u16_le, u32_le, u64_le};
use crate::record::offset::ByteIndex;
use crate::record::signature::{RecordFlags, Signature};
use crate::record::subrecord::{SubrecordRef, Subrecords};

/// The common header length for records and groups.
pub(crate) const HEADER_SIZE: usize = 24;

/// The newest plugin version the retail engine loads.
const MAX_PLUGIN_VERSION: f32 = 1.34;

/// Version and allocation counters from the `TES4` `HEDR` subrecord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HedrFields {
    /// The `HEDR` version; values above 1.34 are rejected.
    pub version: f32,

    /// The record and group count from `HEDR`; groups are included.
    pub record_count: u32,

    /// The next free object ID from `HEDR`.
    pub next_object_id: u32,
}

/// Revision and form-version words at the end of a record header.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecordHeaderTail {
    /// Revision word from header offset `0x10`.
    pub revision: u32,

    /// Form version from header offset `0x14`; 2 in retail.
    pub form_version: u16,

    /// Trailing header word at offset `0x16`; zero in retail.
    pub unknown: u16,
}

/// Metadata from the `TES4` header record.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginHeader {
    /// Record flags; bit `0x1` marks a master file.
    pub flags: RecordFlags,

    /// Version and allocation counters from `HEDR`.
    pub hedr: HedrFields,

    /// Shared record-header tail words.
    pub tail: RecordHeaderTail,

    /// Optional `CNAM` author text.
    pub author: Option<String>,

    /// Optional `SNAM` description text.
    pub description: Option<String>,

    /// The ordered master files with their declared sizes.
    pub masters: Vec<Master>,
}

impl PluginHeader {
    /// Reads only the `TES4` header record from a plugin file.
    ///
    /// Discovery needs the master flag and master list without keeping the
    /// whole plugin bytes in memory.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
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

        let parsed = ParsedHeader::parse(&header_bytes)?;

        Ok(parsed.header)
    }

    /// Tests the `0x1` flag; a master is a base file other plugins may name in
    /// `MAST`.
    #[must_use]
    pub const fn is_master(&self) -> bool {
        self.flags.is_master()
    }

    /// Returns the master filenames in declaration order.
    pub fn master_names(&self) -> impl Iterator<Item = &str> {
        self.masters.iter().map(Master::name)
    }
}

/// One master file declared by a plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Master {
    /// The filename stored in `MAST`.
    name: String,

    /// The size stored in the following `DATA`, or zero when it is absent.
    size: u64,
}

impl Master {
    /// Returns the filename stored in the plugin.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the declared master file size from `DATA`.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }
}

/// Decoded plugin header and the file offset where the group tree starts.
pub(crate) struct ParsedHeader {
    /// Fields collected from the `TES4` record and its subrecords.
    pub(crate) header: PluginHeader,

    /// Offset immediately after the `TES4` data where the first group begins.
    pub(crate) body_start: ByteIndex,
}

impl ParsedHeader {
    /// Parses the first `TES4` record and returns the header and index start.
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self> {
        let signature = Signature::read(bytes, 0)?;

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
            usize::try_from(size).map_err(|_| EsmError::record_overrun_at_start(size))?;
        let header_end = HEADER_SIZE
            .checked_add(data_len)
            .ok_or(EsmError::record_overrun_at_start(size))?;

        if header_end > bytes.len() {
            return Err(EsmError::record_overrun_at_start(size));
        }

        let fields = header_subrecords(bytes, data_len)?;

        if fields.version > MAX_PLUGIN_VERSION {
            return Err(EsmError::VersionTooHigh {
                version: fields.version,
            });
        }

        Ok(Self {
            header: PluginHeader {
                flags,
                hedr: HedrFields {
                    version: fields.version,
                    record_count: fields.record_count,
                    next_object_id: fields.next_object_id,
                },
                tail: RecordHeaderTail {
                    revision: u32_le(bytes, 16)?,
                    form_version: u16_le(bytes, 20)?,
                    unknown: u16_le(bytes, 22)?,
                },
                author: fields.author,
                description: fields.description,
                masters: fields.masters,
            },
            body_start: ByteIndex::new(header_end),
        })
    }
}

/// The subrecord fields collected from the `TES4` record.
struct HeaderFields {
    /// `HEDR` version that determines record layouts.
    version: f32,

    /// `HEDR` record count used when validating the plugin size.
    record_count: u32,

    /// `HEDR` next object ID used for allocation hints.
    next_object_id: u32,

    /// Optional `CNAM` author.
    author: Option<String>,

    /// Optional `SNAM` description.
    description: Option<String>,

    /// Ordered masters with their declared sizes.
    masters: Vec<Master>,

    /// Whether a `HEDR` subrecord has been seen.
    has_hedr: bool,
}

impl HeaderFields {
    /// Applies one header subrecord to the collected fields.
    fn apply(&mut self, subrecord: &SubrecordRef<'_>) -> Result<()> {
        match subrecord.signature() {
            Signature::HEDR => {
                let data = subrecord.data();

                self.version = f32_le(data, 0)?;
                self.record_count = u32_le(data, 4)?;
                self.next_object_id = u32_le(data, 8)?;
                self.has_hedr = true;
            }
            Signature::MAST => {
                self.masters.push(Master {
                    name: cstring(subrecord.data(), 0)?,
                    size: 0,
                });
            }
            Signature::DATA => {
                let offset = subrecord.offset();
                let master = self
                    .masters
                    .last_mut()
                    .ok_or(EsmError::MasterDataWithoutMaster { offset })?;

                master.size = u64_le(subrecord.data(), 0)?;
            }
            Signature::CNAM => {
                self.author = Some(cstring(subrecord.data(), 0)?);
            }
            Signature::SNAM => {
                self.description = Some(cstring(subrecord.data(), 0)?);
            }
            _ => {}
        }

        Ok(())
    }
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
        has_hedr: false,
    };

    while let Some(subrecord) = cursor.next()? {
        fields.apply(&subrecord)?;
    }

    if !fields.has_hedr {
        return Err(EsmError::MissingHedr);
    }

    Ok(fields)
}
