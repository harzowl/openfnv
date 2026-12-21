//! Concrete forms decoded from the first-cell record types.

pub(crate) mod actor;
pub(crate) mod image_space;
pub(crate) mod item;
pub(crate) mod script;
pub(crate) mod settings;
pub(crate) mod weather;
pub(crate) mod world;

pub(crate) use actor::actor_base;
pub(crate) use actor::actor_value;
pub(crate) use actor::appearance;
pub(crate) use actor::class;
pub(crate) use actor::faction;
pub(crate) use actor::perk;
pub(crate) use actor::race;
pub(crate) use actor::voice_type;
pub(crate) use image_space::parameter_data;
pub(crate) use item::armor_addon;
pub(crate) use item::form_list;
pub(crate) use item::item_extra;
pub(crate) use item::leveled_item;
pub(crate) use script::dialogue;
pub(crate) use script::message;
pub(crate) use script::quest;
pub(crate) use weather::climate;
pub(crate) use weather::weather_types;
pub(crate) use world::cell;
pub(crate) use world::landscape;
pub(crate) use world::reference;
pub(crate) use world::region;
pub(crate) use world::static_record;
pub(crate) use world::textures;

use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, GameUnits, Position, Radians, TransformMatrix};
use openfnv_formats_esm::Signature;

use crate::bytes::{flag, i32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::rotation::Rotation;
use crate::signature::{CNAM, DATA, EDID, FULL, INAM, NAMD, ONAM, PNAM, WNAM};
use crate::transform::Transform;

/// Editor ID, display name and flags shared by worldspaces and cells.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Raw flags byte shared by `CELL` and `WRLD` records.
    ///
    /// The world layer interprets bit 7 for cell sky mode; this container keeps
    /// the byte unmodified.
    pub flags: u8,
}

impl Named {
    /// Applies a shared subrecord and returns whether it was handled.
    fn apply(&mut self, signature: Signature, data: &[u8]) -> Result<bool> {
        match signature {
            EDID => self.editor_id = Some(text(signature, data)?),
            FULL => self.name = Some(text(signature, data)?),
            DATA => self.flags = flag(data),
            _ => return Ok(false),
        }

        Ok(true)
    }
}

/// Applies the shared subrecords and passes the rest to `extra`.
fn decode_named<'a>(
    fields: impl IntoIterator<Item = crate::RecordField<'a>>,
    mut extra: impl FnMut(Signature, &'a [u8]) -> Result<()>,
) -> Result<Named> {
    let mut named = Named::default();

    for crate::RecordField { signature, data } in fields {
        if !named.apply(signature, data)? {
            extra(signature, data)?;
        }
    }

    Ok(named)
}

/// Reads a four-byte form link subrecord.
fn link(signature: Signature, data: &[u8]) -> Result<FormId> {
    Ok(FormId::from_raw(uni32_value(signature, data)?))
}

/// A `WRLD` record: shared naming fields and its links.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Worldspace {
    /// Shared editor ID, name and flags.
    pub named: Named,

    /// Climate from `CNAM`.
    pub climate: Option<FormId>,

    /// Base image space from `INAM`.
    pub image_space: Option<FormId>,

    /// Parent worldspace from `WNAM`.
    pub parent: Option<FormId>,

    /// Parent inheritance and default-water values inherited from the record.
    pub inheritance: WorldspaceInheritance,
}

/// Parent inheritance and default-water height carried by one worldspace.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WorldspaceInheritance {
    /// Parent inheritance flags from `PNAM`, defaulting to all bits when a
    /// parent is named.
    pub parent_use_flags: u16,

    /// Default water height from the second float of `NAMD`; zero when absent.
    pub default_water_height: f32,
}

impl Deref for Worldspace {
    type Target = WorldspaceInheritance;

    fn deref(&self) -> &Self::Target {
        &self.inheritance
    }
}

impl DerefMut for Worldspace {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inheritance
    }
}

impl Worldspace {
    /// Decodes a `WRLD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut worldspace = Self::default();
        let mut parent_flags = None;

        for crate::RecordField { signature, data } in fields {
            if worldspace.named.apply(signature, data)? {
                continue;
            }

            match signature {
                CNAM => worldspace.climate = Some(link(signature, data)?),
                INAM => worldspace.image_space = Some(link(signature, data)?),
                WNAM => worldspace.parent = Some(link(signature, data)?),
                NAMD => {
                    let heights = crate::bytes::f32_values(signature, data, 2)?;
                    worldspace.inheritance.default_water_height =
                        heights.get(1).copied().unwrap_or_default();
                }
                PNAM if data.len() >= 2 => {
                    parent_flags = Some(u16::from_le_bytes([data[0], data[1]]));
                }
                _ => {}
            }
        }

        worldspace.inheritance.parent_use_flags =
            parent_flags.unwrap_or(if worldspace.parent.is_some() {
                u16::MAX
            } else {
                0
            });

        Ok(worldspace)
    }
}

/// An exterior cell grid coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellGrid {
    /// Grid X coordinate in cell units, not world units.
    pub x: i32,

    /// Grid Y coordinate in cell units, not world units.
    pub y: i32,
}

impl std::fmt::Display for CellGrid {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

impl CellGrid {
    /// Width of one exterior cell in world units.
    const WORLD_SIZE: f32 = 4096.0;

    /// Returns the width of one exterior cell in world units.
    #[must_use]
    pub const fn world_size() -> GameUnits {
        GameUnits::new(Self::WORLD_SIZE)
    }

    /// Returns the exterior cell grid square containing a world position.
    #[must_use]
    pub fn containing(position: Position) -> Self {
        let size = Self::WORLD_SIZE;

        Self {
            x: (position.x / size).floor() as i32,
            y: (position.y / size).floor() as i32,
        }
    }

    /// Reads the two signed grid words from an `XCLC` data.
    ///
    /// Retail files use eight-byte and twelve-byte forms; the last four bytes
    /// of the longer form are not part of the grid.
    pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<Self> {
        if data.len() < 8 {
            return Err(DataError::wrong_size(signature, data.len(), 8));
        }

        let x = i32_value(signature, data.get(..4).unwrap_or_default())?;
        let y = i32_value(signature, data.get(4..8).unwrap_or_default())?;

        Ok(Self { x, y })
    }
}

/// A static collection: parts placed relative to a single reference.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaticCollection {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Parts in file order.
    pub parts: Vec<StaticCollectionPart>,
}

impl StaticCollection {
    /// Decodes an `SCOL` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut collection = Self::default();
        let mut pending = None;

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => collection.editor_id = Some(text(signature, data)?),
                ONAM => pending = Some(FormId::from_raw(uni32_value(signature, data)?)),
                DATA => {
                    if let Some(base) = pending.take() {
                        collection.parts.push(StaticCollectionPart {
                            base,
                            placements: placements(signature, data)?,
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(collection)
    }
}

/// One `STAT` part of a static collection.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticCollectionPart {
    /// Base static form from `ONAM`.
    pub base: FormId,

    /// Every placement from the following `DATA`.
    pub placements: Vec<CollectionPlacement>,
}

/// Uniform scale applied to one collected placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacementScale {
    /// Uniform scale; `1.0` when the shorter placement omits it.
    pub scale: f32,
}

impl Default for PlacementScale {
    fn default() -> Self {
        Self { scale: 1.0 }
    }
}

/// One placement of a collection part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollectionPlacement {
    /// Position and rotation relative to the collection origin.
    pub transform: Transform,

    /// Uniform scale applied to the placement.
    pub uniform_scale: PlacementScale,
}

impl Deref for CollectionPlacement {
    type Target = PlacementScale;

    fn deref(&self) -> &Self::Target {
        &self.uniform_scale
    }
}

impl DerefMut for CollectionPlacement {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.uniform_scale
    }
}

impl CollectionPlacement {
    /// Builds this part's local column-vector transform relative to its collection reference.
    ///
    /// Angles are radians and uniform scale is applied before translation.
    #[must_use]
    pub fn local_transform(&self) -> TransformMatrix {
        self.transform.pose_matrix(self.scale)
    }
}

/// Reads every 28-byte placement, falling back to the 24-byte form.
fn placements(signature: Signature, data: &[u8]) -> Result<Vec<CollectionPlacement>> {
    let stride = if data.len().is_multiple_of(28) {
        28
    } else {
        24
    };

    if !data.len().is_multiple_of(stride) {
        return Err(DataError::wrong_size(signature, data.len(), stride));
    }

    let mut value = Vec::with_capacity(data.len() / stride);

    for chunk in data.chunks_exact(stride) {
        let read = |offset: usize| {
            let bytes = chunk.get(offset..offset + 4).unwrap_or_default();

            f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        };
        let position = Position {
            x: read(0),
            y: read(4),
            z: read(8),
        };
        let rotation = Rotation::new(
            Radians::new(read(12)),
            Radians::new(read(16)),
            Radians::new(read(20)),
        );
        let scale = if stride == 28 { read(24) } else { 1.0 };

        value.push(CollectionPlacement {
            transform: Transform::new(position, rotation),
            uniform_scale: PlacementScale { scale },
        });
    }

    Ok(value)
}

pub use cell::{Cell, CellDirectionalLight, CellFogPlanes, CellLighting, CellOwnership};
pub use static_record::Static;
