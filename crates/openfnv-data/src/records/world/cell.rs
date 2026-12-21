//! Cell record, grid and interior lighting decoding.

use std::ops::{Deref, DerefMut};

use openfnv_core::{ByteRgba, FormId};
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, i32_value, uni32_value};
use crate::error::{DataError, Result};
use crate::signature::{XCCM, XCIM, XCLC, XCLL, XCLR, XCLW, XOWN, XRNK};

use super::super::{CellGrid, Named, decode_named};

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

    /// Owner form and required faction rank from `XOWN` and `XRNK`.
    pub ownership: CellOwnership,
}

/// Owner form and required faction rank shared by cells and placed references.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CellOwnership {
    /// Owner form from `XOWN`, when present.
    pub owner: Option<FormId>,

    /// Required faction rank from `XRNK`, defaulting to zero.
    pub faction_rank: i32,
}

impl Deref for Cell {
    type Target = CellOwnership;

    fn deref(&self) -> &Self::Target {
        &self.ownership
    }
}

impl DerefMut for Cell {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.ownership
    }
}

/// Offsets and falloff shared by the interior fog planes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellFogPlanes {
    /// Near fog plane; the retail unit is not established here.
    pub fog_near: f32,

    /// Far fog plane; the retail unit is not established here.
    pub fog_far: f32,

    /// Distance where interior fog reaches full opacity.
    pub fog_clip: f32,

    /// Fog falloff exponent from `XCLL`.
    pub fog_power: f32,
}

impl Default for CellFogPlanes {
    fn default() -> Self {
        Self {
            fog_near: 0.0,
            fog_far: 0.0,
            fog_clip: 0.0,
            fog_power: 0.0,
        }
    }
}

/// Directional-light rotation and fade shared by interior lighting.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CellDirectionalLight {
    /// Directional rotation around XY.
    pub directional_xy: u32,

    /// Directional rotation around Z.
    pub directional_z: u32,

    /// Directional-light fade exponent from `XCLL`.
    pub directional_fade: f32,
}

/// Interior cell lighting from `XCLL`.
///
/// The fields mirror the record encoding; the renderer resolves them into
/// `InteriorFog` and lighting owners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellLighting {
    /// Ambient light colour for the interior.
    pub ambient: ByteRgba,

    /// Directional light colour for the interior.
    pub directional: ByteRgba,

    /// Fog colour used by the interior.
    pub fog: ByteRgba,

    /// Fog plane distances and falloff for the interior.
    pub fog_planes: CellFogPlanes,

    /// Directional-light rotation and fade for the interior.
    pub directional_light: CellDirectionalLight,
}

impl Deref for CellLighting {
    type Target = CellFogPlanes;

    fn deref(&self) -> &Self::Target {
        &self.fog_planes
    }
}

impl DerefMut for CellLighting {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.fog_planes
    }
}

impl Cell {
    /// Decodes a `CELL` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut grid = None;
        let mut lighting = None;
        let mut regions = Vec::new();
        let mut climate = None;
        let mut image_space = None;
        let mut water_height = None;
        let mut owner = None;
        let mut faction_rank = 0;
        let named = decode_named(fields, |signature, data| {
            if signature == XCLL {
                lighting = Some(cell_lighting(signature, data)?);
            }

            if signature == XCLC {
                grid = Some(CellGrid::decode(signature, data)?);
            }

            if signature == XCLR {
                for region in cell_regions(signature, data)? {
                    regions.push(region);
                }
            }

            if signature == XCCM {
                climate = Some(FormId::from_raw(crate::bytes::uni32_value(
                    signature, data,
                )?));
            }

            if signature == XCIM {
                image_space = Some(FormId::from_raw(crate::bytes::uni32_value(
                    signature, data,
                )?));
            }

            if signature == XCLW {
                water_height = Some(crate::bytes::f32_value(signature, data)?);
            }

            if signature == XOWN {
                let raw = uni32_value(signature, data)?;
                owner = (raw != 0).then(|| FormId::from_raw(raw));
            }

            if signature == XRNK {
                faction_rank = i32_value(signature, data)?;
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
            ownership: CellOwnership {
                owner,
                faction_rank,
            },
        })
    }

    /// Returns whether the cell's `DATA` flags include a water surface.
    ///
    /// Exterior cells always set it; interiors opt in.
    #[must_use]
    pub const fn has_water(&self) -> bool {
        self.named.flags & CELL_HAS_WATER_FLAG != 0
    }

    /// Returns whether the cell's `DATA` flags mark it as a public place.
    #[must_use]
    pub const fn is_public(&self) -> bool {
        self.named.flags & 0x20 != 0
    }
}

/// Reads the region form list from an `XCLR` data.
fn cell_regions(signature: Signature, data: &[u8]) -> Result<Vec<FormId>> {
    crate::bytes::form_links(signature, data)
}

/// Reads the interior lighting data.
///
/// Retail files store the 40-byte form; the save path appends a trailing
/// value for 44 bytes. The trailing value is not lighting.
fn cell_lighting(signature: Signature, data: &[u8]) -> Result<CellLighting> {
    if data.len() < 40 {
        return Err(DataError::wrong_size(signature, data.len(), 40));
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
        fog_planes: CellFogPlanes {
            fog_near: f32_value(signature, &data[12..16])?,
            fog_far: f32_value(signature, &data[16..20])?,
            fog_clip: f32_value(signature, &data[32..36])?,
            fog_power: f32_value(signature, &data[36..40])?,
        },
        directional_light: CellDirectionalLight {
            directional_xy: crate::bytes::uni32_value(signature, &data[20..24])?,
            directional_z: crate::bytes::uni32_value(signature, &data[24..28])?,
            directional_fade: f32_value(signature, &data[28..32])?,
        },
    })
}
