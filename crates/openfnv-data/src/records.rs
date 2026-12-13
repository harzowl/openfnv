//! Concrete forms decoded from the first-cell record types.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, flag, text, transform, u32_value};
use crate::error::{DataError, Result};
use crate::signature::{DATA, EDID, FULL, MODL, NAME, XCLC, XSCL};

/// A static object.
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

/// A worldspace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Worldspace {
    /// Shared editor ID, name and flags.
    pub named: Named,
}

impl Worldspace {
    /// Decodes a `WRLD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        Ok(Self {
            named: decode_named(fields, |_, _| Ok(()))?,
        })
    }
}

/// An exterior cell grid coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellGrid {
    /// Grid X coordinate.
    pub x: i32,

    /// Grid Y coordinate.
    pub y: i32,
}

/// A cell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cell {
    /// Shared editor ID, name and flags.
    pub named: Named,

    /// Exterior grid from `XCLC`.
    pub grid: Option<CellGrid>,
}

impl Cell {
    /// Decodes a `CELL` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut grid = None;
        let named = decode_named(fields, |signature, data| {
            if signature == XCLC {
                let (x, y) = crate::bytes::grid(signature, data)?;
                grid = Some(CellGrid { x, y });
            }

            Ok(())
        })?;

        Ok(Self { named, grid })
    }
}

/// A three-component vector.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector3 {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

/// A placed reference.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Base form from `NAME`.
    pub base: FormId,

    /// World position from `DATA`.
    pub position: Vector3,

    /// World rotation from `DATA`.
    pub rotation: Vector3,

    /// Uniform scale from `XSCL`, or `1.0` when absent.
    pub scale: f32,
}

impl Reference {
    /// Decodes a `REFR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut editor_id = None;
        let mut base = None;
        let mut position = None;
        let mut rotation = None;
        let mut scale = 1.0;

        for (signature, data) in fields {
            match signature {
                EDID => editor_id = Some(text(signature, data)?),
                NAME => base = Some(FormId::from_raw(u32_value(signature, data)?)),
                DATA => {
                    let values = transform(signature, data)?;
                    position = Some(Vector3 {
                        x: values[0],
                        y: values[1],
                        z: values[2],
                    });
                    rotation = Some(Vector3 {
                        x: values[3],
                        y: values[4],
                        z: values[5],
                    });
                }
                XSCL => scale = f32_value(signature, data)?,
                _ => {}
            }
        }

        Ok(Self {
            editor_id,
            base: base.ok_or(DataError::MissingBase)?,
            position: position.ok_or(DataError::MissingTransform)?,
            rotation: rotation.ok_or(DataError::MissingTransform)?,
            scale,
        })
    }
}
