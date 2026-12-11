//! `REGN` region point lists and region data entries.

use crate::FormId;

use super::super::error::Result;
use super::super::game_string::GameString;
use super::super::signature::Signature;
use super::parse::RecordData;
use super::region_shape::{RegionPoint, RegionShape};
use super::weather::ClimateWeather;

/// One generated grass object entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionGrass {
    /// The grass base FormID.
    pub grass: FormId,

    /// The raw placement flags.
    pub flags: u32,
}

/// The type carried by one `RDAT` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionDataType {
    /// A general entry.
    General,

    /// Objects generated inside the region.
    Objects,

    /// Weather overrides.
    Weather,

    /// The map name.
    Map,

    /// A legacy landscape texture.
    Landscape,

    /// A legacy grass list.
    Grass,

    /// Music and ambient sounds.
    Sound,

    /// Full-detail distant references.
    Imposter,

    /// An unknown data type.
    Other {
        /// The raw type value.
        raw: u32,
    },
}

impl RegionDataType {
    /// Maps a raw `RDAT` type value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::General,
            2 => Self::Objects,
            3 => Self::Weather,
            4 => Self::Map,
            5 => Self::Landscape,
            6 => Self::Grass,
            7 => Self::Sound,
            8 => Self::Imposter,
            other => Self::Other { raw: other },
        }
    }
}

/// The payload attached to one region data entry.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum RegionPayload {
    /// No payload was present.
    #[default]
    Empty,

    /// A weather list.
    Weather {
        /// The list entries.
        entries: Vec<ClimateWeather>,
    },

    /// A map name.
    Map {
        /// The name text.
        name: Option<GameString>,
    },

    /// A legacy landscape texture path.
    Landscape {
        /// The texture path.
        texture: Option<GameString>,
    },

    /// Raw object-placement bytes.
    Objects {
        /// The raw payload.
        data: Vec<u8>,
    },

    /// A legacy grass list.
    Grass {
        /// The list entries.
        entries: Vec<RegionGrass>,
    },

    /// Raw sound bytes.
    Sound {
        /// The raw payload.
        data: Vec<u8>,
    },

    /// Imposter reference FormIDs.
    Imposter {
        /// The reference FormIDs.
        references: Vec<FormId>,
    },

    /// Bytes for a data type this slice does not consume.
    Unknown {
        /// The raw payload.
        data: Vec<u8>,
    },
}

/// One `RDAT` entry and the chunks that follow it.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionData {
    /// The data type.
    pub kind: RegionDataType,

    /// Whether this entry overrides overlapping regions.
    pub overrides: bool,

    /// The override priority, `0..=100`.
    pub priority: u8,

    /// The parsed payload.
    pub payload: RegionPayload,
}

/// A `REGN` region record.
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The parent worldspace from `WNAM`.
    pub worldspace: Option<FormId>,

    /// The map colour from `RCLR`.
    pub color: Option<[u8; 4]>,

    /// Every polygon in the region.
    pub shapes: Vec<RegionShape>,

    /// Every `RDAT` entry.
    pub data: Vec<RegionData>,
}

impl Region {
    /// Returns the highest-weight shape containing a point.
    #[must_use]
    pub fn weight(&self, point: RegionPoint) -> f32 {
        self.shapes
            .iter()
            .map(|shape| shape.weight(point))
            .fold(0.0, f32::max)
    }

    /// Returns whether any shape contains a point.
    #[must_use]
    pub fn contains(&self, point: RegionPoint) -> bool {
        self.shapes.iter().any(|shape| shape.contains(point))
    }

    /// Returns the weather entries from the first weather data entry.
    #[must_use]
    pub fn weather(&self) -> Option<&[ClimateWeather]> {
        self.data.iter().find_map(|entry| match &entry.payload {
            RegionPayload::Weather { entries } if !entries.is_empty() => Some(entries.as_slice()),
            _ => None,
        })
    }
}

impl<'a> RecordData<'a> {
    /// Parses a `REGN` record.
    pub(super) fn region(self) -> Result<Region> {
        let mut region = Region {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            worldspace: None,
            color: None,
            shapes: Vec::new(),
            data: Vec::new(),
        };
        let mut shape: Option<RegionShape> = None;
        let mut entry: Option<RegionData> = None;

        for field in self.fields.iter() {
            match field.signature {
                Signature::WNAM => region.worldspace = Some(field.form_id()?),
                Signature::RCLR => {
                    region.color = Some([
                        field.u8_at(0)?,
                        field.u8_at(1)?,
                        field.u8_at(2)?,
                        field.u8_at(3)?,
                    ]);
                }
                Signature::RPLI => {
                    if let Some(shape) = shape.take() {
                        region.shapes.push(shape);
                    }

                    shape = Some(RegionShape {
                        edge_falloff: field.u32()?,
                        points: Vec::new(),
                    });
                }
                Signature::RPLD => {
                    if let Some(shape) = &mut shape {
                        for point in field.data.chunks_exact(8) {
                            shape.points.push(RegionPoint {
                                x: f32::from_bits(u32::from_le_bytes(
                                    point[0..4].try_into().expect("four bytes"),
                                )),
                                y: f32::from_bits(u32::from_le_bytes(
                                    point[4..8].try_into().expect("four bytes"),
                                )),
                            });
                        }
                    }
                }
                Signature::RDAT => {
                    if let Some(entry) = entry.take() {
                        region.data.push(entry);
                    }

                    entry = Some(RegionData {
                        kind: RegionDataType::from_raw(field.u32()?),
                        overrides: field.u8_at(4)? != 0,
                        priority: field.u8_at(5)?,
                        payload: RegionPayload::Empty,
                    });
                }
                Signature::RDWT => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Weather
                    {
                        entry.payload = RegionPayload::Weather {
                            entries: region_weathers(field)?,
                        };
                    }
                }
                Signature::RDMP => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Map
                    {
                        entry.payload = RegionPayload::Map {
                            name: Some(field.string()),
                        };
                    }
                }
                Signature::ICON => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Landscape
                    {
                        entry.payload = RegionPayload::Landscape {
                            texture: Some(field.string()),
                        };
                    }
                }
                Signature::RDOT => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Objects
                    {
                        entry.payload = RegionPayload::Objects {
                            data: field.data.to_vec(),
                        };
                    }
                }
                Signature::RDSG => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Grass
                    {
                        entry.payload = RegionPayload::Grass {
                            entries: region_grass(field),
                        };
                    }
                }
                Signature::RDID => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Imposter
                    {
                        entry.payload = RegionPayload::Imposter {
                            references: region_imposters(field),
                        };
                    }
                }
                Signature::RDSD | Signature::RDSB | Signature::RDSI | Signature::RDMD => {
                    if let Some(entry) = &mut entry
                        && entry.kind == RegionDataType::Sound
                    {
                        entry.payload = RegionPayload::Sound {
                            data: field.data.to_vec(),
                        };
                    }
                }
                _ => {}
            }
        }

        if let Some(shape) = shape {
            region.shapes.push(shape);
        }

        if let Some(entry) = entry {
            region.data.push(entry);
        }

        region.shapes.retain(|shape| shape.points.len() >= 3);

        Ok(region)
    }
}

/// Reads the 12-byte weather entries in an `RDWT` chunk.
fn region_weathers(
    field: &super::super::subrecords::RawSubrecord<'_>,
) -> Result<Vec<ClimateWeather>> {
    let mut weathers = Vec::new();

    for entry in field.data.chunks_exact(12) {
        let global = u32::from_le_bytes(entry[8..12].try_into().expect("four bytes"));

        weathers.push(ClimateWeather {
            weather: FormId::from_raw(u32::from_le_bytes(
                entry[0..4].try_into().expect("four bytes"),
            )),
            chance: u32::from_le_bytes(entry[4..8].try_into().expect("four bytes")) as i32,
            global: (global != 0).then(|| FormId::from_raw(global)),
        });
    }

    Ok(weathers)
}

/// Reads the 8-byte grass entries in an `RDSG` chunk.
fn region_grass(field: &super::super::subrecords::RawSubrecord<'_>) -> Vec<RegionGrass> {
    field
        .data
        .chunks_exact(8)
        .map(|object| RegionGrass {
            grass: FormId::from_raw(u32::from_le_bytes(
                object[0..4].try_into().expect("four bytes"),
            )),
            flags: u32::from_le_bytes(object[4..8].try_into().expect("four bytes")),
        })
        .collect()
}

/// Reads the 4-byte reference FormIDs in an `RDID` chunk.
fn region_imposters(field: &super::super::subrecords::RawSubrecord<'_>) -> Vec<FormId> {
    field
        .data
        .chunks_exact(4)
        .map(|id| FormId::from_raw(u32::from_le_bytes(id.try_into().expect("four bytes"))))
        .collect()
}
