//! Binary encoding for OpenFNV save files.

use openfnv_core::FormId;
use openfnv_data::{CellGrid, Position, Rotation, Transform};

use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::state::{Place, SaveDocument, SaveState};

/// File magic identifying an OpenFNV save.
pub(crate) const MAGIC: &[u8; 6] = b"OFNVSV";

/// Format version written into every save.
pub const VERSION: u32 = 2;

/// Writes little-endian fields into a growing buffer.
struct Writer {
    /// Accumulated bytes.
    bytes: Vec<u8>,
}

impl Writer {
    /// Creates an empty writer.
    fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    /// Writes one byte.
    fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    /// Writes a little-endian `u32`.
    fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// Writes a little-endian `i32`.
    fn i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// Writes a little-endian `f32`.
    fn f32(&mut self, value: f32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// Writes raw bytes.
    fn raw(&mut self, value: &[u8]) {
        self.bytes.extend_from_slice(value);
    }

    /// Writes a length-prefixed UTF-8 string.
    fn string(&mut self, value: &str) -> Result<()> {
        let len = u32::try_from(value.len())
            .map_err(|_| SaveError::malformed(0, "string is too large"))?;

        self.u32(len);
        self.raw(value.as_bytes());

        Ok(())
    }

    /// Returns the accumulated bytes.
    fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads little-endian fields from a byte slice with bounds checks.
struct Reader<'a> {
    /// Source bytes.
    bytes: &'a [u8],

    /// Current byte offset.
    offset: usize,
}

impl<'a> Reader<'a> {
    /// Opens a reader and validates the magic and format version.
    fn open(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < MAGIC.len() {
            return Err(SaveError::TooShort { size: bytes.len() });
        }

        if &bytes[..MAGIC.len()] != MAGIC {
            return Err(SaveError::BadMagic);
        }

        let mut reader = Self {
            bytes,
            offset: MAGIC.len(),
        };
        let version = reader.u32()?;

        if version != VERSION {
            return Err(SaveError::UnsupportedVersion { version });
        }

        Ok(reader)
    }

    /// Returns how many bytes remain.
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.offset)
    }

    /// Reads exactly `len` bytes.
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or_else(|| SaveError::malformed(self.offset, "field length overflows"))?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| SaveError::malformed(self.offset, "field is truncated"))?;

        self.offset = end;

        Ok(value)
    }

    /// Reads one byte.
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    /// Reads four bytes as a fixed array.
    fn word(&mut self) -> Result<[u8; 4]> {
        let bytes = self.take(4)?;

        Ok([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    /// Reads a little-endian `u32`.
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.word()?))
    }

    /// Reads a little-endian `i32`.
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.word()?))
    }

    /// Reads a little-endian `f32`.
    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.word()?))
    }

    /// Reads a length-prefixed UTF-8 string.
    fn string(&mut self) -> Result<String> {
        let offset = self.offset;
        let len = self.u32()? as usize;

        if len > self.remaining() {
            return Err(SaveError::malformed(
                offset,
                "string length exceeds the remaining data",
            ));
        }

        let bytes = self.take(len)?;

        std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|_| SaveError::malformed(offset + 4, "string is not valid UTF-8"))
    }

    /// Requires that every byte was consumed.
    fn finish(self) -> Result<()> {
        if self.offset != self.bytes.len() {
            return Err(SaveError::malformed(
                self.offset,
                "trailing bytes after the save",
            ));
        }

        Ok(())
    }
}

/// Encodes one complete save document.
pub(crate) fn encode_document(document: &SaveDocument) -> Result<Vec<u8>> {
    document.header.validate()?;

    let mut writer = Writer::new();

    writer.raw(MAGIC);
    writer.u32(VERSION);
    encode_header(&mut writer, &document.header)?;
    encode_state(&mut writer, &document.state)?;
    encode_plugins(&mut writer, &document.plugins)?;

    Ok(writer.finish())
}

/// Decodes one complete save document.
pub(crate) fn decode_document(bytes: &[u8]) -> Result<SaveDocument> {
    let mut reader = Reader::open(bytes)?;
    let header = decode_header(&mut reader)?;
    let state = decode_state(&mut reader)?;
    let plugins = decode_plugins(&mut reader)?;

    reader.finish()?;

    Ok(SaveDocument {
        header,
        plugins,
        state,
    })
}

/// Decodes only the header fields for save lists.
pub(crate) fn decode_header_bytes(bytes: &[u8]) -> Result<Header> {
    let mut reader = Reader::open(bytes)?;

    decode_header(&mut reader)
}

/// Writes the header metadata.
fn encode_header(writer: &mut Writer, header: &Header) -> Result<()> {
    writer.u32(header.save_number);
    writer.string(&header.player_name)?;
    writer.string(&header.location)?;
    writer.string(&header.play_time)
}

/// Reads and validates header metadata.
fn decode_header(reader: &mut Reader<'_>) -> Result<Header> {
    let header = Header {
        save_number: reader.u32()?,
        player_name: reader.string()?,
        location: reader.string()?,
        play_time: reader.string()?,
    };

    header.validate()?;

    Ok(header)
}

/// Writes the place, transform and changed globals.
fn encode_state(writer: &mut Writer, state: &SaveState) -> Result<()> {
    encode_place(writer, state.place);
    encode_transform(writer, state.transform);
    encode_globals(writer, &state.globals)
}

/// Reads the place, transform and changed globals.
fn decode_state(reader: &mut Reader<'_>) -> Result<SaveState> {
    let place = decode_place(reader)?;
    let transform = decode_transform(reader)?;
    let globals = decode_globals(reader)?;

    Ok(SaveState {
        place,
        transform,
        globals,
    })
}

/// Writes the place discriminant and identifiers.
fn encode_place(writer: &mut Writer, place: Place) {
    match place {
        Place::Interior { cell } => {
            writer.u8(0);
            writer.u32(cell.raw());
        }
        Place::Exterior { worldspace, grid } => {
            writer.u8(1);
            writer.u32(worldspace.raw());
            writer.i32(grid.x);
            writer.i32(grid.y);
        }
    }
}

/// Reads the place discriminant and identifiers.
fn decode_place(reader: &mut Reader<'_>) -> Result<Place> {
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
        _ => Err(SaveError::malformed(offset, "unknown place kind")),
    }
}

/// Writes the six transform floats.
fn encode_transform(writer: &mut Writer, transform: Transform) {
    let position = transform.position;
    let rotation = transform.rotation;

    for value in [
        position.x,
        position.y,
        position.z,
        rotation.pitch,
        rotation.roll,
        rotation.yaw,
    ] {
        writer.f32(value);
    }
}

/// Reads the six transform floats.
fn decode_transform(reader: &mut Reader<'_>) -> Result<Transform> {
    let position = Position::new(reader.f32()?, reader.f32()?, reader.f32()?);
    let rotation = Rotation {
        pitch: reader.f32()?,
        roll: reader.f32()?,
        yaw: reader.f32()?,
    };

    Ok(Transform::new(position, rotation))
}

/// Writes changed global FormID/value pairs.
fn encode_globals(writer: &mut Writer, globals: &[(FormId, f32)]) -> Result<()> {
    let count =
        u32::try_from(globals.len()).map_err(|_| SaveError::malformed(0, "too many globals"))?;

    writer.u32(count);

    for &(form, value) in globals {
        writer.u32(form.raw());
        writer.f32(value);
    }

    Ok(())
}

/// Reads changed global FormID/value pairs.
fn decode_globals(reader: &mut Reader<'_>) -> Result<Vec<(FormId, f32)>> {
    let offset = reader.offset;
    let count = reader.u32()? as usize;

    if count > reader.remaining() / 8 {
        return Err(SaveError::malformed(
            offset,
            "global count exceeds the remaining data",
        ));
    }

    let mut globals = Vec::with_capacity(count);

    for _ in 0..count {
        globals.push((FormId::from_raw(reader.u32()?), reader.f32()?));
    }

    Ok(globals)
}

/// Writes the plugin load order.
fn encode_plugins(writer: &mut Writer, plugins: &[String]) -> Result<()> {
    let count =
        u32::try_from(plugins.len()).map_err(|_| SaveError::malformed(0, "too many plugins"))?;

    writer.u32(count);

    for plugin in plugins {
        writer.string(plugin)?;
    }

    Ok(())
}

/// Reads the plugin load order.
fn decode_plugins(reader: &mut Reader<'_>) -> Result<Vec<String>> {
    let offset = reader.offset;
    let count = reader.u32()? as usize;

    if count > reader.remaining() / 4 {
        return Err(SaveError::malformed(
            offset,
            "plugin count exceeds the remaining data",
        ));
    }

    let mut plugins = Vec::with_capacity(count);

    for _ in 0..count {
        plugins.push(reader.string()?);
    }

    Ok(plugins)
}
