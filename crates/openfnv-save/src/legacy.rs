//! Migration readers for earlier OpenFNV save wire versions.

use openfnv_core::FormId;
use openfnv_data::{CellGrid, Position, Rotation, Transform};

use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::state::{ChangedGlobal, Place, SaveDocument, SaveInventoryState, SaveState};

/// Magic used by the earlier hand-rolled OpenFNV wire versions.
pub(crate) const LEGACY_MAGIC: &[u8; 6] = b"OFNVSV";

/// Legacy wire version 1 fixed debug-save record.
const LEGACY_V1_VERSION: u32 = 1;

/// Legacy wire version 2 hand-rolled header, state and plugin record.
const LEGACY_V2_VERSION: u32 = 2;

/// Exact byte length of a legacy version 1 debug save.
const LEGACY_V1_LEN: usize = 38;

/// Length of the legacy magic and version header.
const LEGACY_HEADER_LEN: usize = LEGACY_MAGIC.len() + 4;

/// Largest accepted save file.
const MAX_SAVE_BYTES: usize = 64 * 1024 * 1024;

/// Returns whether bytes start with the legacy magic.
pub(crate) fn is_legacy(bytes: &[u8]) -> bool {
    bytes.starts_with(LEGACY_MAGIC)
}

impl Header {
    /// Decodes only a legacy save header for save-list metadata.
    pub(crate) fn decode_legacy(bytes: &[u8]) -> Result<Self> {
        let mut reader = LegacyReader::open(bytes)?;
        let version = reader.version;

        match version {
            LEGACY_V1_VERSION => {
                let document = decode_v1(bytes)?;

                Ok(document.header)
            }
            LEGACY_V2_VERSION => {
                let header = decode_header_after_envelope(&mut reader)?;
                header.validate()?;

                Ok(header)
            }
            _ => Err(SaveError::UnsupportedVersion { version }),
        }
    }
}

impl SaveDocument {
    /// Decodes a legacy OFNVSV save and migrates it to the current document type.
    pub(crate) fn decode_legacy(bytes: &[u8]) -> Result<Self> {
        let version = version_at(bytes)?;

        match version {
            LEGACY_V1_VERSION => decode_v1(bytes),
            LEGACY_V2_VERSION => decode_v2(bytes),
            _ => Err(SaveError::UnsupportedVersion { version }),
        }
    }
}

/// Reads the version word at the legacy header offset.
fn version_at(bytes: &[u8]) -> Result<u32> {
    if bytes.len() < LEGACY_HEADER_LEN {
        return Err(SaveError::TooShort { size: bytes.len() });
    }

    Ok(u32::from_le_bytes([
        bytes[LEGACY_MAGIC.len()],
        bytes[LEGACY_MAGIC.len() + 1],
        bytes[LEGACY_MAGIC.len() + 2],
        bytes[LEGACY_MAGIC.len() + 3],
    ]))
}

/// Decodes the fixed version 1 debug save from its flat position and rotation bytes.
///
/// The legacy bytes are an explicit encoding boundary; runtime state uses
/// `Transform` and `Rotation` owners.
fn decode_v1(bytes: &[u8]) -> Result<SaveDocument> {
    if bytes.len() != LEGACY_V1_LEN {
        return Err(SaveError::malformed(format!(
            "legacy version 1 save has {} bytes instead of {LEGACY_V1_LEN}",
            bytes.len()
        )));
    }

    let cell = FormId::from_raw(u32::from_le_bytes([
        bytes[10], bytes[11], bytes[12], bytes[13],
    ]));
    let position = Position::new(f32_at(bytes, 14), f32_at(bytes, 18), f32_at(bytes, 22));
    let rotation = Rotation {
        pitch: f32_at(bytes, 26),
        roll: f32_at(bytes, 30),
        yaw: f32_at(bytes, 34),
    };
    let document = SaveDocument {
        header: Header {
            save_number: 1,
            player_name: "Courier".to_string(),
            location: String::new(),
            play_time: crate::header::format_play_time(0),
        },
        plugins: Vec::new(),
        state: empty_state(
            Place::Interior { cell },
            Transform::new(position, rotation),
            Vec::new(),
        ),
    };

    document.validate()?;

    Ok(document)
}

/// Builds a save state with default inventory, character, script and opening sections.
fn empty_state(place: Place, transform: Transform, globals: Vec<ChangedGlobal>) -> SaveState {
    SaveState {
        place,
        transform,
        globals,
        inventory: SaveInventoryState::default(),
        character: Default::default(),
        script: Default::default(),
        opening: Default::default(),
    }
}

/// Reads one little-endian float from the legacy fixed record.
fn f32_at(bytes: &[u8], offset: usize) -> f32 {
    let mut value = [0u8; 4];

    if let Some(raw) = bytes.get(offset..offset + 4) {
        value.copy_from_slice(raw);
    }

    f32::from_le_bytes(value)
}

/// Decodes the legacy version 2 hand-rolled save layout.
fn decode_v2(bytes: &[u8]) -> Result<SaveDocument> {
    let mut reader = LegacyReader::open(bytes)?;

    if reader.version != LEGACY_V2_VERSION {
        return Err(SaveError::UnsupportedVersion {
            version: reader.version,
        });
    }

    let header = decode_header_after_envelope(&mut reader)?;
    let place = decode_legacy_place(&mut reader)?;
    let transform = decode_legacy_transform(&mut reader)?;
    let globals = decode_legacy_globals(&mut reader)?;
    let plugins = decode_legacy_plugins(&mut reader)?;
    reader.finish()?;

    let document = SaveDocument {
        header,
        plugins,
        state: empty_state(place, transform, globals),
    };

    document.validate()?;

    Ok(document)
}

/// Reads and validates a legacy version 2 header.
fn decode_header_after_envelope(reader: &mut LegacyReader<'_>) -> Result<Header> {
    let header = Header {
        save_number: reader.u32()?,
        player_name: reader.string()?,
        location: reader.string()?,
        play_time: reader.string()?,
    };

    header.validate()?;

    Ok(header)
}

/// Reads a legacy version 2 place discriminant and ids.
fn decode_legacy_place(reader: &mut LegacyReader<'_>) -> Result<Place> {
    let offset = reader.offset;

    match reader.u8()? {
        0 => Ok(Place::Interior {
            cell: FormId::from_raw(reader.u32()?),
        }),
        1 => Ok(Place::Exterior {
            worldspace: FormId::from_raw(reader.u32()?),
            grid: CellGrid {
                x: reader.i32()?,
                y: reader.i32()?,
            },
        }),
        _ => Err(SaveError::malformed(format!(
            "unknown place kind at offset {offset}"
        ))),
    }
}

/// Reads the legacy six-float transform record from its encoding boundary.
fn decode_legacy_transform(reader: &mut LegacyReader<'_>) -> Result<Transform> {
    let position = Position::new(reader.f32()?, reader.f32()?, reader.f32()?);
    let rotation = Rotation {
        pitch: reader.f32()?,
        roll: reader.f32()?,
        yaw: reader.f32()?,
    };

    Ok(Transform::new(position, rotation))
}

/// Reads bounded legacy global entries.
fn decode_legacy_globals(reader: &mut LegacyReader<'_>) -> Result<Vec<ChangedGlobal>> {
    let offset = reader.offset;
    let count = reader.u32()? as usize;

    if count > reader.remaining() / 8 {
        return Err(SaveError::malformed(format!(
            "global count exceeds remaining data at offset {offset}"
        )));
    }

    let mut globals = Vec::with_capacity(count);

    for _ in 0..count {
        globals.push(ChangedGlobal {
            form: FormId::from_raw(reader.u32()?),
            amount: crate::GlobalValue {
                value: reader.f32()?,
            },
        });
    }

    Ok(globals)
}

/// Reads bounded legacy plugin names.
fn decode_legacy_plugins(reader: &mut LegacyReader<'_>) -> Result<Vec<String>> {
    let offset = reader.offset;
    let count = reader.u32()? as usize;

    if count > reader.remaining() / 4 {
        return Err(SaveError::malformed(format!(
            "plugin count exceeds remaining data at offset {offset}"
        )));
    }

    let mut plugins = Vec::with_capacity(count);

    for _ in 0..count {
        plugins.push(reader.string()?);
    }

    Ok(plugins)
}

/// Bounds-checked reader for the legacy v2 hand-rolled layout.
struct LegacyReader<'a> {
    /// Source save bytes.
    bytes: &'a [u8],

    /// Offset after the magic and version words.
    offset: usize,

    /// Wire version read from the header.
    version: u32,
}

impl<'a> LegacyReader<'a> {
    /// Opens the legacy envelope and validates its magic and version.
    fn open(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < LEGACY_MAGIC.len() {
            return Err(SaveError::TooShort { size: bytes.len() });
        }

        if &bytes[..LEGACY_MAGIC.len()] != LEGACY_MAGIC {
            return Err(SaveError::BadMagic);
        }

        if bytes.len() > MAX_SAVE_BYTES {
            return Err(SaveError::TooLarge { size: bytes.len() });
        }

        if bytes.len() < LEGACY_HEADER_LEN {
            return Err(SaveError::TooShort { size: bytes.len() });
        }

        let version = version_at(bytes)?;

        if !matches!(version, LEGACY_V1_VERSION | LEGACY_V2_VERSION) {
            return Err(SaveError::UnsupportedVersion { version });
        }

        Ok(Self {
            bytes,
            offset: LEGACY_HEADER_LEN,
            version,
        })
    }

    /// Returns bytes left after the current offset.
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.offset)
    }

    /// Reads exactly `len` bytes or reports a truncated field.
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or_else(|| SaveError::malformed("legacy field length overflows"))?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| SaveError::malformed("legacy field is truncated"))?;

        self.offset = end;

        Ok(value)
    }

    /// Reads one unsigned byte from the current legacy field offset.
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    /// Reads a little-endian 32-bit unsigned integer.
    fn u32(&mut self) -> Result<u32> {
        let raw = self.take(4)?;

        Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    /// Reads a little-endian signed 32-bit grid coordinate.
    fn i32(&mut self) -> Result<i32> {
        let raw = self.take(4)?;

        Ok(i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    /// Reads a little-endian IEEE 754 floating-point component.
    fn f32(&mut self) -> Result<f32> {
        let raw = self.take(4)?;

        Ok(f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    /// Reads a length-prefixed UTF-8 string.
    fn string(&mut self) -> Result<String> {
        let offset = self.offset;
        let len = self.u32()? as usize;

        if len > self.remaining() {
            return Err(SaveError::malformed(format!(
                "legacy string length exceeds remaining data at offset {offset}"
            )));
        }

        let raw = self.take(len)?;

        std::str::from_utf8(raw).map(str::to_string).map_err(|_| {
            SaveError::malformed(format!("legacy string is not UTF-8 at offset {offset}"))
        })
    }

    /// Requires that the legacy document consumed every input byte.
    fn finish(self) -> Result<()> {
        if self.offset != self.bytes.len() {
            return Err(SaveError::malformed("trailing bytes after legacy save"));
        }

        Ok(())
    }
}
