//! Concrete forms decoded from the first-cell record types.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, flag, text, transform, u32_value};
use crate::error::{DataError, Result};
use crate::rotation::Rotation;
use crate::signature::{CNAM, DATA, EDID, FULL, MODL, NAME, ONAM, XCLC, XCLL, XSCL, XTEL};
use crate::transform::Transform;
use crate::weather::WeatherColor;

/// A `STAT` model reference; doors reuse the same fields.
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

    /// Flags from `DATA`.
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

/// A `WRLD` record: shared naming fields and a climate link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Worldspace {
    /// Shared editor ID, name and flags.
    pub named: Named,

    /// Climate from `CNAM`.
    pub climate: Option<FormId>,
}

impl Worldspace {
    /// Decodes a `WRLD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut climate = None;
        let named = decode_named(fields, |signature, data| {
            if signature == CNAM {
                climate = Some(FormId::from_raw(crate::bytes::u32_value(signature, data)?));
            }

            Ok(())
        })?;

        Ok(Self { named, climate })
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

/// A `CELL` record: naming fields, exterior grid and interior lighting.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cell {
    /// Shared editor ID, name and flags.
    pub named: Named,

    /// Exterior grid from `XCLC`.
    pub grid: Option<CellGrid>,

    /// Interior lighting from `XCLL`.
    pub lighting: Option<CellLighting>,
}

/// Interior cell lighting from `XCLL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellLighting {
    /// Ambient light colour for the interior.
    pub ambient: WeatherColor,

    /// Directional light colour for the interior.
    pub directional: WeatherColor,

    /// Fog colour used by the interior.
    pub fog: WeatherColor,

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
        let named = decode_named(fields, |signature, data| {
            if signature == XCLL {
                lighting = Some(cell_lighting(signature, data)?);
            }

            if signature == XCLC {
                let (x, y) = crate::bytes::grid(signature, data)?;
                grid = Some(CellGrid { x, y });
            }

            Ok(())
        })?;

        Ok(Self {
            named,
            grid,
            lighting,
        })
    }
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

    let color = |offset: usize| WeatherColor {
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
        let position = Vector3 {
            x: read(0),
            y: read(4),
            z: read(8),
        };
        let rotation = Rotation::from_array([read(12), read(16), read(20)]);
        let scale = if stride == 28 { read(24) } else { 1.0 };

        value.push(CollectionPlacement {
            transform: Transform::new(position, rotation),
            scale,
        });
    }

    Ok(value)
}

/// World-space position or offset used by records and the save format.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector3 {
    /// X component in world units.
    pub x: f32,

    /// Y component in world units.
    pub y: f32,

    /// Z component in world units.
    pub z: f32,
}

impl Vector3 {
    /// No axis conversion; components are stored as given.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Returns the X, Y, Z array used by the file and save formats.
    #[must_use]
    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    /// Builds a vector from the X, Y, Z array used by the formats.
    #[must_use]
    pub const fn from_array(values: [f32; 3]) -> Self {
        Self {
            x: values[0],
            y: values[1],
            z: values[2],
        }
    }
}

/// A `REFR` record: base form, world pose and optional teleport link.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Base form from `NAME`.
    pub base: FormId,

    /// World position and rotation from `DATA`.
    pub transform: Transform,

    /// Uniform scale from `XSCL`, or `1.0` when absent.
    pub scale: f32,

    /// Load-door link from `XTEL`.
    pub teleport: Option<Teleport>,
}

/// A load-door destination from `XTEL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Teleport {
    /// Linked reference in the destination cell.
    pub door: FormId,

    /// Destination position and rotation.
    pub transform: Transform,
}

impl Reference {
    /// Decodes a `REFR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut editor_id = None;
        let mut base = None;
        let mut pose = None;
        let mut scale = 1.0;
        let mut teleport = None;

        for (signature, data) in fields {
            match signature {
                EDID => editor_id = Some(text(signature, data)?),
                NAME => base = Some(FormId::from_raw(u32_value(signature, data)?)),
                DATA => {
                    let values = transform(signature, data)?;
                    pose = Some(Transform::new(
                        Vector3::new(values[0], values[1], values[2]),
                        Rotation::from_array([values[3], values[4], values[5]]),
                    ));
                }
                XSCL => scale = f32_value(signature, data)?,
                XTEL => {
                    if data.len() < 32 {
                        return Err(DataError::WrongSize {
                            signature,
                            size: data.len(),
                            expected: 32,
                        });
                    }

                    teleport = Some(Teleport {
                        door: FormId::from_raw(u32_value(signature, &data[..4])?),
                        transform: Transform::new(
                            Vector3::new(
                                f32_value(signature, &data[4..8])?,
                                f32_value(signature, &data[8..12])?,
                                f32_value(signature, &data[12..16])?,
                            ),
                            Rotation::from_array([
                                f32_value(signature, &data[16..20])?,
                                f32_value(signature, &data[20..24])?,
                                f32_value(signature, &data[24..28])?,
                            ]),
                        ),
                    });
                }
                _ => {}
            }
        }

        Ok(Self {
            editor_id,
            base: base.ok_or(DataError::MissingBase)?,
            transform: pose.ok_or(DataError::MissingTransform)?,
            scale,
            teleport,
        })
    }
}
