//! Cell and player pose encoding.

use openfnv_core::FormId;
use openfnv_data::{Position, Rotation, Transform};

use crate::error::{Result, SaveError};

/// Leading bytes that identify a debug save.
const MAGIC: [u8; 6] = *b"OFNVSV";

/// Written after the magic; readers reject any other value.
pub const VERSION: u32 = 1;

/// Encoded length in bytes: magic, version, FormID and six floats.
pub const LEN: usize = 38;

/// The state restored by a debug save.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    /// ID of the cell the player was in, as stored by the world.
    pub cell: FormId,

    /// Player position and rotation.
    pub transform: Transform,
}

impl State {
    /// Encodes the state to exactly [`LEN`] bytes.
    ///
    /// The layout matches the decode in [`Self::from_bytes`].
    #[must_use]
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(LEN);

        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&VERSION.to_le_bytes());
        bytes.extend_from_slice(&self.cell.raw().to_le_bytes());

        let position = self.transform.position;
        let rotation = self.transform.rotation;

        for value in [
            position.x,
            position.y,
            position.z,
            rotation.pitch,
            rotation.roll,
            rotation.yaw,
        ] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }

        bytes
    }

    /// Decodes a state from exactly one encoded record.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < MAGIC.len() {
            return Err(SaveError::TooShort { size: bytes.len() });
        }

        if bytes[..MAGIC.len()] != MAGIC {
            return Err(SaveError::BadMagic);
        }

        if bytes.len() != LEN {
            return Err(SaveError::WrongLength { size: bytes.len() });
        }

        let version = read_u32(bytes, 6);

        if version != VERSION {
            return Err(SaveError::UnsupportedVersion { version });
        }

        let cell = FormId::from_raw(read_u32(bytes, 10));
        let mut values = [0.0f32; 6];

        for (index, value) in values.iter_mut().enumerate() {
            let start = 14 + index * 4;
            *value = f32::from_le_bytes(read_array(bytes, start));
        }

        Ok(Self {
            cell,
            transform: Transform {
                position: Position::new(values[0], values[1], values[2]),
                rotation: Rotation {
                    pitch: values[3],
                    roll: values[4],
                    yaw: values[5],
                },
            },
        })
    }
}

/// Reads a little-endian `u32` at an offset.
///
/// The caller must have length-checked the slice first.
fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(read_array(bytes, offset))
}

/// Reads four bytes at an offset, panicking when fewer remain.
fn read_array(bytes: &[u8], offset: usize) -> [u8; 4] {
    let mut value = [0u8; 4];
    value.copy_from_slice(&bytes[offset..offset + 4]);
    value
}
