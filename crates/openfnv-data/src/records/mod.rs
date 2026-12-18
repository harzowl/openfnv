//! Concrete forms decoded from the first-cell record types.

pub(crate) mod actor_base;
pub(crate) mod armor_addon;
pub(crate) mod climate;
pub(crate) mod form_list;
pub(crate) mod image_space;
pub(crate) mod item;
pub(crate) mod item_extra;
pub(crate) mod landscape;
pub(crate) mod leveled_item;
pub(crate) mod parameter_data;
pub(crate) mod quest;
pub(crate) mod reference;
pub(crate) mod region;
pub(crate) mod script;
pub(crate) mod settings;
pub(crate) mod textures;
pub(crate) mod weather;
pub(crate) mod weather_types;

use openfnv_core::{ByteRgba, FormId, GameUnits, Position, Radians};
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, flag, text, u32_value};
use crate::error::{DataError, Result};
use crate::rotation::Rotation;
use crate::signature::{
    CNAM, DATA, EDID, FULL, INAM, MODL, NAMD, ONAM, PNAM, WNAM, XCCM, XCIM, XCLC, XCLL, XCLR, XCLW,
};
use crate::transform::Transform;

/// A `STAT` model reference; doors and activators reuse the same fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Static {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Model path from `MODL`.
    pub model: Option<String>,
}

impl Static {
    /// Decodes a `STAT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut value = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => value.editor_id = Some(text(signature, data)?),
                MODL => value.model = Some(text(signature, data)?),
                _ => {}
            }
        }

        Ok(value)
    }
}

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
    fields: impl IntoIterator<Item = (Signature, &'a [u8])>,
    mut extra: impl FnMut(Signature, &'a [u8]) -> Result<()>,
) -> Result<Named> {
    let mut named = Named::default();

    for (signature, data) in fields {
        if !named.apply(signature, data)? {
            extra(signature, data)?;
        }
    }

    Ok(named)
}

/// Reads a four-byte form link subrecord.
fn link(signature: Signature, data: &[u8]) -> Result<FormId> {
    Ok(FormId::from_raw(u32_value(signature, data)?))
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

    /// Parent inheritance flags from `PNAM`, defaulting to all bits when a
    /// parent is named.
    pub parent_use_flags: u16,

    /// Default water height from the second float of `NAMD`; zero when absent.
    pub default_water_height: f32,
}

impl Worldspace {
    /// Decodes a `WRLD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut worldspace = Self::default();
        let mut parent_flags = None;

        for (signature, data) in fields {
            if worldspace.named.apply(signature, data)? {
                continue;
            }

            match signature {
                CNAM => worldspace.climate = Some(link(signature, data)?),
                INAM => worldspace.image_space = Some(link(signature, data)?),
                WNAM => worldspace.parent = Some(link(signature, data)?),
                NAMD => {
                    let heights = crate::bytes::f32_array::<2>(signature, data)?;
                    worldspace.default_water_height = heights[1];
                }
                PNAM if data.len() >= 2 => {
                    parent_flags = Some(u16::from_le_bytes([data[0], data[1]]));
                }
                _ => {}
            }
        }

        worldspace.parent_use_flags = parent_flags.unwrap_or(if worldspace.parent.is_some() {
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
}

/// Cell `DATA` flag selecting whether the cell has a water surface.
const CELL_HAS_WATER_FLAG: u8 = 0x2;

/// `XCLW` value that tells the engine to use the worldspace default height.
const INHERIT_WATER_HEIGHT: f32 = f32::MAX;

/// A `CELL` record: naming fields, exterior grid and interior lighting.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cell {
    /// Shared editor ID, name and flags.
    pub named: Named,

    /// Exterior grid from `XCLC`.
    pub grid: Option<CellGrid>,

    /// Interior lighting from `XCLL`.
    pub lighting: Option<CellLighting>,

    /// Region forms from `XCLR`, in file order.
    pub regions: Vec<FormId>,

    /// Interior climate from `XCCM`.
    pub climate: Option<FormId>,

    /// Cell image space from `XCIM`.
    pub image_space: Option<FormId>,

    /// Explicit water height from `XCLW`.
    ///
    /// `None` when the cell has no water flag or inherits the worldspace
    /// default with the `FLT_MAX` sentinel.
    pub water_height: Option<f32>,
}

/// Interior cell lighting from `XCLL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellLighting {
    /// Ambient light colour for the interior.
    pub ambient: ByteRgba,

    /// Directional light colour for the interior.
    pub directional: ByteRgba,

    /// Fog colour used by the interior.
    pub fog: ByteRgba,

    /// Near fog plane; the retail unit is not established here.
    pub fog_near: f32,

    /// Far fog plane; the retail unit is not established here.
    pub fog_far: f32,

    /// Directional rotation around XY.
    pub directional_xy: u32,

    /// Directional rotation around Z.
    pub directional_z: u32,

    /// Directional-light fade exponent from `XCLL`.
    pub directional_fade: f32,

    /// Distance where interior fog reaches full opacity.
    pub fog_clip: f32,

    /// Fog falloff exponent from `XCLL`.
    pub fog_power: f32,
}

impl Cell {
    /// Decodes a `CELL` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut grid = None;
        let mut lighting = None;
        let mut regions = Vec::new();
        let mut climate = None;
        let mut image_space = None;
        let mut water_height = None;
        let named = decode_named(fields, |signature, data| {
            if signature == XCLL {
                lighting = Some(cell_lighting(signature, data)?);
            }

            if signature == XCLC {
                let (x, y) = crate::bytes::grid(signature, data)?;
                grid = Some(CellGrid { x, y });
            }

            if signature == XCLR {
                for region in cell_regions(signature, data)? {
                    regions.push(region);
                }
            }

            if signature == XCCM {
                climate = Some(FormId::from_raw(crate::bytes::u32_value(signature, data)?));
            }

            if signature == XCIM {
                image_space = Some(FormId::from_raw(crate::bytes::u32_value(signature, data)?));
            }

            if signature == XCLW {
                water_height = Some(crate::bytes::f32_value(signature, data)?);
            }

            Ok(())
        })?;

        let has_water = named.flags & CELL_HAS_WATER_FLAG != 0;

        Ok(Self {
            named,
            grid,
            lighting,
            regions,
            climate,
            image_space,
            water_height: water_height
                .filter(|height| has_water && *height != INHERIT_WATER_HEIGHT),
        })
    }

    /// Returns whether the cell's `DATA` flags include a water surface.
    ///
    /// Exterior cells always set it; interiors opt in.
    #[must_use]
    pub const fn has_water(&self) -> bool {
        self.named.flags & CELL_HAS_WATER_FLAG != 0
    }
}

/// Reads the region form list from an `XCLR` payload.
fn cell_regions(signature: Signature, data: &[u8]) -> Result<Vec<FormId>> {
    if !data.len().is_multiple_of(4) {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 4,
        });
    }

    Ok(data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| FormId::from_raw(u32::from_le_bytes(*chunk)))
        .collect())
}

/// Reads the interior lighting payload.
///
/// Retail files store the 40-byte form; the save path appends a trailing
/// value for 44 bytes. The trailing value is not lighting.
fn cell_lighting(signature: Signature, data: &[u8]) -> Result<CellLighting> {
    if data.len() < 40 {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 40,
        });
    }

    let color = |offset: usize| ByteRgba {
        red: data[offset],
        green: data[offset + 1],
        blue: data[offset + 2],
        alpha: data[offset + 3],
    };

    Ok(CellLighting {
        ambient: color(0),
        directional: color(4),
        fog: color(8),
        fog_near: f32_value(signature, &data[12..16])?,
        fog_far: f32_value(signature, &data[16..20])?,
        directional_xy: crate::bytes::u32_value(signature, &data[20..24])?,
        directional_z: crate::bytes::u32_value(signature, &data[24..28])?,
        directional_fade: f32_value(signature, &data[28..32])?,
        fog_clip: f32_value(signature, &data[32..36])?,
        fog_power: f32_value(signature, &data[36..40])?,
    })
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
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut collection = Self::default();
        let mut pending = None;

        for (signature, data) in fields {
            match signature {
                EDID => collection.editor_id = Some(text(signature, data)?),
                ONAM => pending = Some(FormId::from_raw(u32_value(signature, data)?)),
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

/// One placement of a collection part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollectionPlacement {
    /// Position and rotation relative to the collection origin.
    pub transform: Transform,

    /// Uniform scale; `1.0` when the shorter placement omits it.
    pub scale: f32,
}

/// Reads every 28-byte placement, falling back to the 24-byte form.
fn placements(signature: Signature, data: &[u8]) -> Result<Vec<CollectionPlacement>> {
    let stride = if data.len().is_multiple_of(28) {
        28
    } else {
        24
    };

    if !data.len().is_multiple_of(stride) {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: stride,
        });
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
            scale,
        });
    }

    Ok(value)
}
