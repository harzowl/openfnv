//! MessagePack codec and legacy wire-version migration for OpenFNV saves.

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::legacy::{LEGACY_MAGIC, is_legacy};
use crate::state::SaveDocument;

/// Save file magic.
pub(crate) const MAGIC: &[u8; 8] = b"OPENFNV\0";

/// Wire-format version written by current builds.
///
/// Additive fields do not change this. A breaking field change does.
pub(crate) const VERSION: u32 = 2;

/// Length of the magic and version header.
const HEADER_LEN: usize = MAGIC.len() + 4;

/// Largest accepted save file.
const MAX_SAVE_BYTES: usize = 64 * 1024 * 1024;

impl SaveDocument {
    /// Encodes one complete save document.
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;

        let payload = rmp_serde::to_vec_named(self)
            .map_err(|error| SaveError::malformed(format!("encode failed: {error}")))?;
        let mut bytes = Vec::with_capacity(HEADER_LEN + payload.len());

        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(&payload);

        Ok(bytes)
    }
}

/// Format detected from a save file's magic bytes.
enum Format {
    /// Current MessagePack format behind the OPENFNV magic.
    Current,

    /// Legacy hand-rolled format behind the OFNVSV magic.
    Legacy,
}

/// Classifies a save file by magic before decoding its version.
fn format(bytes: &[u8]) -> Result<Format> {
    if bytes.len() < LEGACY_MAGIC.len() {
        return Err(SaveError::TooShort { size: bytes.len() });
    }

    if bytes.starts_with(MAGIC) {
        return Ok(Format::Current);
    }

    if is_legacy(bytes) {
        return Ok(Format::Legacy);
    }

    Err(SaveError::BadMagic)
}

impl SaveDocument {
    /// Decodes one complete save document, migrating legacy wire versions.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        match format(bytes)? {
            Format::Current => {
                let document: Self = decode_named(payload(bytes)?)?;
                document.validate()?;

                Ok(document)
            }
            Format::Legacy => Self::decode_legacy(bytes),
        }
    }
}

impl Header {
    /// Decodes only the header fields from a bounded prefix of a save file.
    ///
    /// `file_len` is the full on-disk length, so size limits still apply even
    /// though only the prefix is read.
    pub(crate) fn decode_prefix(bytes: &[u8], file_len: u64) -> Result<Self> {
        if file_len > MAX_SAVE_BYTES as u64 {
            return Err(SaveError::TooLarge {
                size: usize::try_from(file_len).unwrap_or(usize::MAX),
            });
        }

        match format(bytes)? {
            Format::Current => decode_header_payload(payload(bytes)?),
            Format::Legacy => Self::decode_legacy(bytes),
        }
    }
}

/// Decodes the first map entry (`header`) from a MessagePack save payload.
///
/// Serde's map accessor consumes the whole document map, so the metadata path
/// reads the leading map header and header value directly from the bounded
/// prefix and stops before the plugin and state payloads.
fn decode_header_payload(payload: &[u8]) -> Result<Header> {
    let mut bytes = payload;
    let entries = read_map_len(&mut bytes)?;

    if entries == 0 {
        return Err(SaveError::malformed("save map has no header field"));
    }

    let key = read_str(&mut bytes)?;

    if key != "header" {
        return Err(SaveError::malformed(
            "save metadata must start with the header field",
        ));
    }

    let mut remaining = bytes;
    let mut deserializer = rmp_serde::Deserializer::new(&mut remaining);
    let header = Header::deserialize(&mut deserializer)
        .map_err(|error| SaveError::malformed(format!("decode failed: {error}")))?;

    header.validate()?;

    Ok(header)
}

/// Reads one MessagePack map header and advances past it.
fn read_map_len(bytes: &mut &[u8]) -> Result<usize> {
    let marker = take_byte(bytes)?;

    match marker {
        0x80..=0x8f => Ok(usize::from(marker & 0x0f)),
        0xde => Ok(usize::from(take_u16_be(bytes)?)),
        0xdf => usize::try_from(take_u32_be(bytes)?)
            .map_err(|_| SaveError::malformed("save map length does not fit this platform")),
        _ => Err(SaveError::malformed("save payload is not a map")),
    }
}

/// Reads one MessagePack string and returns its UTF-8 text.
fn read_str<'a>(bytes: &mut &'a [u8]) -> Result<&'a str> {
    let marker = take_byte(bytes)?;
    let len = match marker {
        0xa0..=0xbf => usize::from(marker & 0x1f),
        0xd9 => usize::from(take_byte(bytes)?),
        0xda => usize::from(take_u16_be(bytes)?),
        0xdb => usize::try_from(take_u32_be(bytes)?)
            .map_err(|_| SaveError::malformed("save string length does not fit this platform"))?,
        _ => return Err(SaveError::malformed("save map key is not a string")),
    };
    let (value, rest) = bytes
        .split_at_checked(len)
        .ok_or_else(|| SaveError::malformed("save map key is truncated"))?;
    *bytes = rest;

    std::str::from_utf8(value).map_err(|_| SaveError::malformed("save map key is not UTF-8"))
}

/// Takes one byte from the bounded save prefix.
fn take_byte(bytes: &mut &[u8]) -> Result<u8> {
    let (first, rest) = bytes
        .split_first()
        .ok_or_else(|| SaveError::malformed("save metadata is truncated"))?;
    *bytes = rest;

    Ok(*first)
}

/// Takes `length` bytes from the bounded save prefix and advances past them.
fn take_prefix<'a>(bytes: &mut &'a [u8], length: usize) -> Result<&'a [u8]> {
    let (value, rest) = bytes
        .split_at_checked(length)
        .ok_or_else(|| SaveError::malformed("save metadata is truncated"))?;
    *bytes = rest;

    Ok(value)
}

/// Reads one big-endian `u16` from a two-byte prefix.
fn read_u16_be(value: &[u8]) -> u16 {
    let first = value.first().copied().unwrap_or_default();
    let second = value.get(1).copied().unwrap_or_default();

    u16::from_be_bytes([first, second])
}

/// Reads one big-endian `u32` from a four-byte prefix.
fn read_u32_be(value: &[u8]) -> u32 {
    let first = value.first().copied().unwrap_or_default();
    let second = value.get(1).copied().unwrap_or_default();
    let third = value.get(2).copied().unwrap_or_default();
    let fourth = value.get(3).copied().unwrap_or_default();

    u32::from_be_bytes([first, second, third, fourth])
}

/// Takes one big-endian `u16` from the bounded save prefix.
fn take_u16_be(bytes: &mut &[u8]) -> Result<u16> {
    let value = take_prefix(bytes, 2)?;

    Ok(read_u16_be(value))
}

/// Takes one big-endian `u32` from the bounded save prefix.
fn take_u32_be(bytes: &mut &[u8]) -> Result<u32> {
    let value = take_prefix(bytes, 4)?;

    Ok(read_u32_be(value))
}

/// Decodes one named MessagePack payload and rejects trailing bytes.
fn decode_named<T>(payload: &[u8]) -> Result<T>
where
    T: DeserializeOwned,
{
    let mut remaining = payload;
    let mut deserializer = rmp_serde::Deserializer::new(&mut remaining);
    let value = T::deserialize(&mut deserializer)
        .map_err(|error| SaveError::malformed(format!("decode failed: {error}")))?;

    if !remaining.is_empty() {
        return Err(SaveError::malformed("trailing bytes after the save"));
    }

    Ok(value)
}

/// Validates a current-envelope save and returns its MessagePack payload.
fn payload(bytes: &[u8]) -> Result<&[u8]> {
    if bytes.len() < HEADER_LEN {
        return Err(SaveError::TooShort { size: bytes.len() });
    }

    if &bytes[..MAGIC.len()] != MAGIC {
        return Err(SaveError::BadMagic);
    }

    if bytes.len() > MAX_SAVE_BYTES {
        return Err(SaveError::TooLarge { size: bytes.len() });
    }

    let version = u32::from_le_bytes([
        bytes[MAGIC.len()],
        bytes[MAGIC.len() + 1],
        bytes[MAGIC.len() + 2],
        bytes[MAGIC.len() + 3],
    ]);

    if version != VERSION {
        return Err(SaveError::UnsupportedVersion { version });
    }

    Ok(&bytes[HEADER_LEN..])
}

impl SaveDocument {
    /// Validates save metadata and finite state values.
    pub(crate) fn validate(&self) -> Result<()> {
        self.header.validate()?;

        let transform = self.state.transform;

        if !transform.position.x.is_finite()
            || !transform.position.y.is_finite()
            || !transform.position.z.is_finite()
        {
            return Err(SaveError::malformed("save contains a non-finite position"));
        }

        if !transform.rotation.pitch.is_finite()
            || !transform.rotation.roll.is_finite()
            || !transform.rotation.yaw.is_finite()
        {
            return Err(SaveError::malformed("save contains a non-finite rotation"));
        }

        for global in &self.state.globals {
            if !global.value.is_finite() {
                return Err(SaveError::malformed("save contains a non-finite global"));
            }
        }

        for inventory in &self.state.inventory.inventories {
            for stack in &inventory.stacks {
                if !stack.condition.is_finite() {
                    return Err(SaveError::malformed(
                        "save contains a non-finite item condition",
                    ));
                }
            }
        }

        Ok(())
    }
}
