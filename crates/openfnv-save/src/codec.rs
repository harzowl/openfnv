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

/// Save list metadata read without decoding the full state.
#[derive(Debug, Deserialize)]
struct HeaderEnvelope {
    /// Save metadata from the document map.
    header: Header,
}

/// Encodes one complete save document.
pub(crate) fn encode_document(document: &SaveDocument) -> Result<Vec<u8>> {
    validate_document(document)?;

    let payload = rmp_serde::to_vec_named(document)
        .map_err(|error| SaveError::malformed(format!("encode failed: {error}")))?;
    let mut bytes = Vec::with_capacity(HEADER_LEN + payload.len());

    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&payload);

    Ok(bytes)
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

/// Decodes one complete save document, migrating legacy wire versions.
pub(crate) fn decode_document(bytes: &[u8]) -> Result<SaveDocument> {
    match format(bytes)? {
        Format::Current => {
            let document: SaveDocument = decode_named(payload(bytes)?)?;
            validate_document(&document)?;

            Ok(document)
        }
        Format::Legacy => crate::legacy::decode_document(bytes),
    }
}

/// Decodes only the header fields for save lists and legacy metadata.
pub(crate) fn decode_header_bytes(bytes: &[u8]) -> Result<Header> {
    match format(bytes)? {
        Format::Current => {
            let envelope: HeaderEnvelope = decode_named(payload(bytes)?)?;
            let header = envelope.header;

            header.validate()?;

            Ok(header)
        }
        Format::Legacy => crate::legacy::decode_header(bytes),
    }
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

/// Validates save metadata and finite state values.
pub(crate) fn validate_document(document: &SaveDocument) -> Result<()> {
    document.header.validate()?;

    let transform = document.state.transform;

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

    for global in &document.state.globals {
        if !global.value.is_finite() {
            return Err(SaveError::malformed("save contains a non-finite global"));
        }
    }

    Ok(())
}
