//! The `LODSettings/<worldspace>.DLODSettings` header.
//!
//! The file is a 24-byte little-endian header. It names the terrain-LOD
//! quad-tree levels, the worldspace cell bounds, and the object-block level.

use super::error::{Result, TerrainError};

/// One worldspace's distance-terrain settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DlodSettings {
    /// The finest terrain-LOD level, in cells per block.
    pub min_level: u32,

    /// The level at which distant blocks start loading.
    pub max_level: u32,

    /// The root level, normally the worldspace size in cells.
    pub root_level: u32,

    /// South-west cell coordinates.
    pub south_west: (i16, i16),

    /// North-east cell coordinates.
    pub north_east: (i16, i16),

    /// The object-LOD block level.
    pub block_level: u32,
}

impl DlodSettings {
    /// The serialized size in bytes.
    pub const LENGTH: usize = 24;

    /// Decodes a shipped `DLODSettings` payload.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < Self::LENGTH {
            return Err(TerrainError::BadLodSettingsSize {
                actual: bytes.len(),
            });
        }

        Ok(Self {
            min_level: u32::from_le_bytes(bytes[0..4].try_into().expect("four bytes")),
            max_level: u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes")),
            root_level: u32::from_le_bytes(bytes[8..12].try_into().expect("four bytes")),
            south_west: (
                i16::from_le_bytes(bytes[12..14].try_into().expect("two bytes")),
                i16::from_le_bytes(bytes[14..16].try_into().expect("two bytes")),
            ),
            north_east: (
                i16::from_le_bytes(bytes[16..18].try_into().expect("two bytes")),
                i16::from_le_bytes(bytes[18..20].try_into().expect("two bytes")),
            ),
            block_level: u32::from_le_bytes(bytes[20..24].try_into().expect("four bytes")),
        })
    }

    /// Returns whether a cell lies inside the worldspace bounds.
    #[must_use]
    pub fn contains(&self, x: i32, y: i32) -> bool {
        let (west, south) = self.south_west;
        let (east, north) = self.north_east;

        (i32::from(west)..=i32::from(east)).contains(&x)
            && (i32::from(south)..=i32::from(north)).contains(&y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_wasteland_header() {
        let bytes = [
            4u32.to_le_bytes().as_slice(),
            32u32.to_le_bytes().as_slice(),
            128u32.to_le_bytes().as_slice(),
            (-64i16).to_le_bytes().as_slice(),
            (-64i16).to_le_bytes().as_slice(),
            63i16.to_le_bytes().as_slice(),
            63i16.to_le_bytes().as_slice(),
            4u32.to_le_bytes().as_slice(),
        ]
        .concat();
        let settings = DlodSettings::parse(&bytes).expect("settings parse");

        assert_eq!(settings.min_level, 4);
        assert_eq!(settings.max_level, 32);
        assert_eq!(settings.root_level, 128);
        assert_eq!(settings.south_west, (-64, -64));
        assert_eq!(settings.north_east, (63, 63));
        assert_eq!(settings.block_level, 4);
        assert!(settings.contains(-18, 0));
        assert!(!settings.contains(64, 0));
    }

    #[test]
    fn rejects_short_payloads() {
        assert!(DlodSettings::parse(&[0; 23]).is_err());
    }
}
