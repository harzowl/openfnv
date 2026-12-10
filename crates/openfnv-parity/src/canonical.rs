//! Canonical plugin dump.
//!
//! The dump is a structural view of a plugin file: every group and record in
//! file order, the record header fields, the stored body hash and the
//! subrecords in order. It is not the typed record model; it is the byte-level
//! evidence used to compare two readers.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use flate2::read::ZlibDecoder;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// The common record and group header length.
const HEADER_SIZE: usize = 24;

/// The size field offset.
const SIZE_OFFSET: usize = 4;

/// The record flags offset.
const FLAGS_OFFSET: usize = 8;

/// The record FormID offset.
const FORM_ID_OFFSET: usize = 12;

/// The record revision offset.
const REVISION_OFFSET: usize = 16;

/// The record form-version offset.
const FORM_VERSION_OFFSET: usize = 20;

/// The record unknown offset.
const UNKNOWN_OFFSET: usize = 22;

/// The group label offset.
const GROUP_LABEL_OFFSET: usize = 8;

/// The group type offset.
const GROUP_KIND_OFFSET: usize = 12;

/// The compressed-record flag.
const COMPRESSED: u32 = 0x0004_0000;

/// The extended subrecord signature.
const EXTENDED: [u8; 4] = *b"XXXX";

/// The maximum group depth.
const MAX_DEPTH: usize = 32;

/// One canonical record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordDump {
    /// Record signature.
    pub signature: [u8; 4],

    /// File-local FormID.
    pub form_id: u32,

    /// Raw record flags.
    pub flags: u32,

    /// Revision value.
    pub revision: u32,

    /// Form version.
    pub form_version: u16,

    /// Trailing unknown value.
    pub unknown: u16,

    /// Stored data size, including any compression prefix.
    pub data_size: u32,

    /// SHA-256 of the stored data.
    pub data_sha256: String,

    /// Enclosing group index, if any.
    pub group: Option<usize>,

    /// Subrecords in file order.
    pub subrecords: Vec<SubrecordDump>,
}

/// One canonical subrecord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubrecordDump {
    /// Subrecord signature.
    pub signature: [u8; 4],

    /// Decoded data length.
    pub size: u32,

    /// SHA-256 of the decoded data.
    pub data_sha256: String,
}

/// One canonical group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDump {
    /// Group label.
    pub label: [u8; 4],

    /// Group type.
    pub kind: i32,

    /// Declared size, including the header.
    pub size: u32,

    /// Nesting depth.
    pub depth: u16,

    /// Enclosing group index, if any.
    pub parent: Option<usize>,
}

/// Canonical structural dump of one plugin file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CanonicalDump {
    /// Groups in file order.
    pub groups: Vec<GroupDump>,

    /// Records in file order.
    pub records: Vec<RecordDump>,
}

impl CanonicalDump {
    /// Reads a plugin from its bytes.
    pub fn read(bytes: &[u8]) -> Result<Self, CanonicalError> {
        let mut dump = Self::default();
        read_range(bytes, 0, bytes.len(), None, 0, &mut dump)?;

        Ok(dump)
    }

    /// Counts records by signature, including the `TES4` header.
    #[must_use]
    pub fn signature_counts(&self) -> BTreeMap<[u8; 4], usize> {
        let mut counts = BTreeMap::new();
        for record in &self.records {
            *counts.entry(record.signature).or_insert(0) += 1;
        }
        counts
    }

    /// Returns the distinct record signatures.
    #[must_use]
    pub fn signatures(&self) -> BTreeSet<[u8; 4]> {
        self.records.iter().map(|record| record.signature).collect()
    }

    /// Counts subrecords by signature across every record.
    #[must_use]
    pub fn subrecord_signature_counts(&self) -> BTreeMap<[u8; 4], usize> {
        let mut counts = BTreeMap::new();
        for record in &self.records {
            for subrecord in &record.subrecords {
                *counts.entry(subrecord.signature).or_insert(0) += 1;
            }
        }
        counts
    }

    /// Returns the canonical digest of the dump.
    #[must_use]
    pub fn digest(&self) -> String {
        let mut bytes = Vec::new();
        for group in &self.groups {
            bytes.extend_from_slice(b"G");
            bytes.extend_from_slice(&group.label);
            bytes.extend_from_slice(&group.kind.to_le_bytes());
            bytes.extend_from_slice(&group.size.to_le_bytes());
            bytes.extend_from_slice(&group.depth.to_le_bytes());
            bytes.extend_from_slice(&group.parent.map_or(u32::MAX, |p| p as u32).to_le_bytes());
        }
        for record in &self.records {
            bytes.extend_from_slice(b"R");
            bytes.extend_from_slice(&record.signature);
            bytes.extend_from_slice(&record.form_id.to_le_bytes());
            bytes.extend_from_slice(&record.flags.to_le_bytes());
            bytes.extend_from_slice(&record.revision.to_le_bytes());
            bytes.extend_from_slice(&record.form_version.to_le_bytes());
            bytes.extend_from_slice(&record.unknown.to_le_bytes());
            bytes.extend_from_slice(&record.data_size.to_le_bytes());
            bytes.extend_from_slice(&record.group.map_or(u32::MAX, |g| g as u32).to_le_bytes());
            bytes.extend_from_slice(record.data_sha256.as_bytes());
            for subrecord in &record.subrecords {
                bytes.extend_from_slice(b"S");
                bytes.extend_from_slice(&subrecord.signature);
                bytes.extend_from_slice(&subrecord.size.to_le_bytes());
                bytes.extend_from_slice(subrecord.data_sha256.as_bytes());
            }
        }

        format!("sha256:{:x}", Sha256::digest(&bytes))
    }
}

/// A canonical dump failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CanonicalError {
    /// The file ends inside a header, size or payload.
    #[error("truncated at {offset}")]
    Truncated {
        /// Byte offset.
        offset: usize,
    },

    /// A record or group runs past its parent.
    #[error("overrun at {offset}")]
    Overrun {
        /// Byte offset.
        offset: usize,
    },

    /// A group is smaller than its header.
    #[error("group at {offset} is too small")]
    GroupTooSmall {
        /// Byte offset.
        offset: usize,
    },

    /// Group nesting is too deep.
    #[error("group nesting exceeds {limit} at {offset}")]
    Depth {
        /// Byte offset.
        offset: usize,

        /// Limit.
        limit: usize,
    },

    /// A compressed record could not be decoded.
    #[error("compressed record at {offset} is invalid")]
    Compression {
        /// Byte offset.
        offset: usize,
    },

    /// A subrecord runs past its record.
    #[error("subrecord at {offset} overruns its record")]
    Subrecord {
        /// Byte offset.
        offset: usize,
    },
}

fn read_range(
    bytes: &[u8],
    start: usize,
    end: usize,
    parent: Option<usize>,
    depth: usize,
    dump: &mut CanonicalDump,
) -> Result<(), CanonicalError> {
    let mut offset = start;
    while offset < end {
        let signature = read_signature(bytes, offset)?;
        if signature == *b"GRUP" {
            offset = read_group(bytes, offset, end, parent, depth, dump)?;
        } else {
            offset = read_record(bytes, offset, end, parent, dump)?;
        }
    }

    Ok(())
}

fn read_group(
    bytes: &[u8],
    offset: usize,
    parent_end: usize,
    parent: Option<usize>,
    depth: usize,
    dump: &mut CanonicalDump,
) -> Result<usize, CanonicalError> {
    if depth >= MAX_DEPTH {
        return Err(CanonicalError::Depth {
            offset,
            limit: MAX_DEPTH,
        });
    }
    let size = read_u32(bytes, offset + SIZE_OFFSET)?;
    if size < HEADER_SIZE as u32 {
        return Err(CanonicalError::GroupTooSmall { offset });
    }
    let end = offset
        .checked_add(size as usize)
        .ok_or(CanonicalError::Overrun { offset })?;
    if end > parent_end {
        return Err(CanonicalError::Overrun { offset });
    }
    let label = read_bytes::<4>(bytes, offset + GROUP_LABEL_OFFSET)?;
    let kind = i32::from_le_bytes(read_bytes::<4>(bytes, offset + GROUP_KIND_OFFSET)?);
    let index = dump.groups.len();
    dump.groups.push(GroupDump {
        label,
        kind,
        size,
        depth: depth as u16,
        parent,
    });
    read_range(
        bytes,
        offset + HEADER_SIZE,
        end,
        Some(index),
        depth + 1,
        dump,
    )?;

    Ok(end)
}

fn read_record(
    bytes: &[u8],
    offset: usize,
    parent_end: usize,
    parent: Option<usize>,
    dump: &mut CanonicalDump,
) -> Result<usize, CanonicalError> {
    let size = read_u32(bytes, offset + SIZE_OFFSET)?;
    let data_offset = offset
        .checked_add(HEADER_SIZE)
        .ok_or(CanonicalError::Overrun { offset })?;
    let end = data_offset
        .checked_add(size as usize)
        .ok_or(CanonicalError::Overrun { offset })?;
    if end > parent_end {
        return Err(CanonicalError::Overrun { offset });
    }
    let signature = read_signature(bytes, offset)?;
    let flags = read_u32(bytes, offset + FLAGS_OFFSET)?;
    let form_id = read_u32(bytes, offset + FORM_ID_OFFSET)?;
    let revision = read_u32(bytes, offset + REVISION_OFFSET)?;
    let form_version = read_u16(bytes, offset + FORM_VERSION_OFFSET)?;
    let unknown = read_u16(bytes, offset + UNKNOWN_OFFSET)?;
    let stored = &bytes[data_offset..end];
    let decoded = if flags & COMPRESSED != 0 {
        decompress(stored, offset)?
    } else {
        stored.to_vec()
    };
    let subrecords = read_subrecords(&decoded)?;
    dump.records.push(RecordDump {
        signature,
        form_id,
        flags,
        revision,
        form_version,
        unknown,
        data_size: size,
        data_sha256: hash(stored),
        group: parent,
        subrecords,
    });

    Ok(end)
}

fn read_subrecords(bytes: &[u8]) -> Result<Vec<SubrecordDump>, CanonicalError> {
    let mut subrecords = Vec::new();
    let mut offset = 0;
    while offset < bytes.len() {
        let signature = read_signature(bytes, offset)?;
        let mut size = u32::from(read_u16(bytes, offset + 4)?);
        let mut data_offset = offset + 6;
        if signature == EXTENDED && size == 4 {
            size = read_u32(bytes, offset + 6)?;
            data_offset = offset + 12;
            // The next subrecord header follows the XXXX payload.
            let next = read_signature(bytes, offset + 10)?;
            let data_end = subrecord_end(data_offset, size, offset, bytes.len())?;
            subrecords.push(SubrecordDump {
                signature: next,
                size,
                data_sha256: hash(&bytes[data_offset..data_end]),
            });
            offset = data_end;
            continue;
        }
        let data_end = subrecord_end(data_offset, size, offset, bytes.len())?;
        subrecords.push(SubrecordDump {
            signature,
            size,
            data_sha256: hash(&bytes[data_offset..data_end]),
        });
        offset = data_end;
    }

    Ok(subrecords)
}

fn subrecord_end(
    data_offset: usize,
    size: u32,
    offset: usize,
    length: usize,
) -> Result<usize, CanonicalError> {
    let end = data_offset
        .checked_add(size as usize)
        .ok_or(CanonicalError::Subrecord { offset })?;
    if end > length {
        return Err(CanonicalError::Subrecord { offset });
    }

    Ok(end)
}

fn decompress(stored: &[u8], offset: usize) -> Result<Vec<u8>, CanonicalError> {
    if stored.len() < 4 {
        return Err(CanonicalError::Compression { offset });
    }
    let expected = u32::from_le_bytes(
        stored[..4]
            .try_into()
            .map_err(|_| CanonicalError::Compression { offset })?,
    );
    let mut decoder = ZlibDecoder::new(&stored[4..]);
    let mut output = Vec::new();
    decoder
        .read_to_end(&mut output)
        .map_err(|_| CanonicalError::Compression { offset })?;
    if output.len() != expected as usize {
        return Err(CanonicalError::Compression { offset });
    }

    Ok(output)
}

fn hash(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn read_signature(bytes: &[u8], offset: usize) -> Result<[u8; 4], CanonicalError> {
    read_bytes::<4>(bytes, offset)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, CanonicalError> {
    Ok(u16::from_le_bytes(read_bytes::<2>(bytes, offset)?))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, CanonicalError> {
    Ok(u32::from_le_bytes(read_bytes::<4>(bytes, offset)?))
}

fn read_bytes<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], CanonicalError> {
    let end = offset
        .checked_add(N)
        .ok_or(CanonicalError::Truncated { offset })?;
    bytes
        .get(offset..end)
        .ok_or(CanonicalError::Truncated { offset })?
        .try_into()
        .map_err(|_| CanonicalError::Truncated { offset })
}
