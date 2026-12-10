//! Typed parsers for the supported record signatures.

use crate::FormId;

use super::super::error::Result;
use super::super::game_string::GameString;
use super::super::signature::{RecordFlags, Signature};
use super::super::subrecords::RawSubrecord;
use super::fields::FieldSet;
use super::types::*;
use super::water::{PlaceableWater, WaterColor, WaterType};

/// The fields plus the header values shared by every typed record.
pub(super) struct RecordData<'a> {
    fields: FieldSet<'a>,
    form_id: FormId,
    flags: RecordFlags,
}

impl<'a> RecordData<'a> {
    /// Bundles a parsed field set with its record header values.
    pub(super) const fn new(fields: FieldSet<'a>, form_id: FormId, flags: RecordFlags) -> Self {
        Self {
            fields,
            form_id,
            flags,
        }
    }

    /// Parses a `WRLD` record.
    pub(super) fn worldspace(self) -> Result<Worldspace> {
        let default_land_height = self
            .fields
            .first(Signature::DNAM)
            .map(|field| field.f32_at(0))
            .transpose()?;
        let default_water_height = self
            .fields
            .first(Signature::DNAM)
            .map(|field| field.f32_at(4))
            .transpose()?;

        Ok(Worldspace {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            data_flags: self.fields.u8(Signature::DATA)?,
            parent: self.fields.form_id(Signature::WNAM)?,
            parent_flags: self
                .fields
                .first(Signature::PNAM)
                .map(|field| field.u16_at(0))
                .transpose()?,
            water_type: self.fields.form_id(Signature::NAM2)?,
            lod_water_type: self.fields.form_id(Signature::NAM3)?,
            lod_water_height: self
                .fields
                .first(Signature::NAM4)
                .map(|field| field.f32_at(0))
                .transpose()?,
            default_land_height,
            default_water_height,
        })
    }

    /// Parses a `CELL` record.
    pub(super) fn cell(self) -> Result<Cell> {
        let grid = self
            .fields
            .first(Signature::XCLC)
            .map(cell_grid)
            .transpose()?;

        Ok(Cell {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            data_flags: self.fields.u8(Signature::DATA)?,
            grid,
            water_height: self
                .fields
                .first(Signature::XCLW)
                .map(|field| field.f32_at(0))
                .transpose()?,
            water_type: self.fields.form_id(Signature::XCWT)?,
        })
    }

    /// Parses a `LAND` record.
    pub(super) fn landscape(self) -> Result<Landscape> {
        let data = self
            .fields
            .u32(Signature::DATA)?
            .map_or(LandscapeData::default(), LandscapeData::from_raw);
        let mut base_textures = Vec::new();
        let mut alpha_layers: Vec<LandscapeAlphaLayer> = Vec::new();

        for field in self.fields.iter() {
            match field.signature {
                Signature::BTXT => base_textures.push(landscape_layer(field)?),
                Signature::ATXT => alpha_layers.push(LandscapeAlphaLayer {
                    texture: landscape_layer(field)?,
                    vertex_weights: None,
                }),
                Signature::VTXT => {
                    if let Some(layer) = alpha_layers.last_mut() {
                        append_weights(layer, field);
                    }
                }
                _ => {}
            }
        }

        Ok(Landscape {
            form_id: self.form_id,
            flags: self.flags,
            data,
            vertex_heights: self.first_bytes(Signature::VHGT),
            vertex_normals: self.first_bytes(Signature::VNML),
            vertex_colors: self.first_bytes(Signature::VCLR),
            base_textures,
            alpha_layers,
        })
    }

    /// Parses a `REFR` record.
    pub(super) fn reference(self) -> Result<Reference> {
        let placement = self
            .fields
            .first(Signature::DATA)
            .map(reference_placement)
            .transpose()?;
        let scale = self
            .fields
            .first(Signature::XSCL)
            .map(|field| field.f32_at(0))
            .transpose()?;
        let enable_parent = self
            .fields
            .first(Signature::XESP)
            .map(enable_parent)
            .transpose()?;
        let teleport = self
            .fields
            .first(Signature::XTEL)
            .map(reference_teleport)
            .transpose()?;

        Ok(Reference {
            form_id: self.form_id,
            flags: self.flags,
            base: self.fields.form_id(Signature::NAME)?,
            placement,
            scale,
            enable_parent,
            teleport,
        })
    }

    /// Parses a `WATR` record.
    pub(super) fn water_type(self) -> Result<WaterType> {
        let opacity = self.fields.u8(Signature::ANAM)?.unwrap_or(255);
        let flags = self.fields.u8(Signature::FNAM)?.unwrap_or(0);
        let damage = self
            .fields
            .first(Signature::DATA)
            .filter(|field| field.data.len() >= 2)
            .map(|field| field.u16_at(0))
            .transpose()?
            .unwrap_or(0);
        let mut water = WaterType {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            opacity,
            flags,
            damage,
            shallow: WaterColor::DEFAULT_SHALLOW,
            deep: WaterColor::DEFAULT_DEEP,
            reflection: WaterColor::DEFAULT_REFLECTION,
            fog_near: 0.0,
            fog_far: 0.0,
            fog_amount: 0.0,
        };

        if let Some(field) = self.fields.first(Signature::DNAM)
            && field.data.len() >= 52
        {
            water.shallow = water_color(field, 40)?;
            water.deep = water_color(field, 44)?;
            water.reflection = water_color(field, 48)?;
            water.fog_near = field.f32_at(32)?;
            water.fog_far = field.f32_at(36)?;
            water.fog_amount = if field.data.len() >= 136 {
                field.f32_at(132)?
            } else {
                0.0
            };
        }

        Ok(water)
    }

    /// Parses a `STAT` record.
    pub(super) fn static_record(self) -> Result<Static> {
        Ok(Static {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            model: self.model(),
        })
    }

    /// Parses a model-bearing base record that has no richer consumer yet.
    pub(super) fn model_record(self, signature: Signature) -> Result<ModelRecord> {
        Ok(ModelRecord {
            signature,
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            model: self.model(),
        })
    }

    /// Parses an `MSTT` record.
    pub(super) fn movable_static(self) -> Result<MovableStatic> {
        Ok(MovableStatic {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            model: self.model(),
            data_flags: self.fields.u8(Signature::DATA)?,
        })
    }

    /// Parses an `SCOL` record.
    pub(super) fn static_collection(self) -> Result<StaticCollection> {
        let mut parts = Vec::new();
        let mut pending = None;

        for field in self.fields.iter() {
            if field.signature == Signature::ONAM {
                pending = Some(field.form_id()?);
            } else if field.signature == Signature::DATA
                && let Some(form_id) = pending.take()
            {
                parts.push(StaticCollectionPart {
                    form_id,
                    placements: collection_placements(field)?,
                });
            }
        }

        Ok(StaticCollection {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            parts,
        })
    }

    /// Parses an `LTEX` record.
    pub(super) fn landscape_texture(self) -> Result<LandscapeTexture> {
        Ok(LandscapeTexture {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            texture_set: self.fields.form_id(Signature::TNAM)?,
        })
    }

    /// Parses a `TXST` record.
    pub(super) fn texture_set(self) -> Result<TextureSet> {
        Ok(TextureSet {
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            base_image: self.fields.string(Signature::TX00),
            normal_map: self.fields.string(Signature::TX01),
        })
    }

    /// Returns the editor identifier when present.
    fn editor_id(&self) -> Option<GameString> {
        self.fields.string(Signature::EDID)
    }

    /// Returns the model path when present.
    fn model(&self) -> Option<GameString> {
        self.fields.string(Signature::MODL)
    }

    /// Returns the object bounds when present.
    fn object_bounds(&self, signature: Signature) -> Result<Option<ObjectBounds>> {
        self.fields
            .first(signature)
            .map(|field| {
                Ok(ObjectBounds {
                    min: Vector3 {
                        x: f32::from(field.i16_at(0)?),
                        y: f32::from(field.i16_at(2)?),
                        z: f32::from(field.i16_at(4)?),
                    },
                    max: Vector3 {
                        x: f32::from(field.i16_at(6)?),
                        y: f32::from(field.i16_at(8)?),
                        z: f32::from(field.i16_at(10)?),
                    },
                })
            })
            .transpose()
    }

    /// Parses a `PWAT` record.
    pub(super) fn placeable_water(self) -> Result<PlaceableWater> {
        Ok(PlaceableWater {
            bounds: self.object_bounds(Signature::OBND)?,
            form_id: self.form_id,
            model: self.model(),
            water_type: self
                .fields
                .first(Signature::DNAM)
                .map(|field| field.form_id_at(4))
                .transpose()?,
        })
    }

    /// Copies the first matching field's bytes.
    fn first_bytes(&self, signature: Signature) -> Option<Vec<u8>> {
        self.fields
            .first(signature)
            .map(|field| field.data.to_vec())
    }
}

/// Reads the 12-byte `XCLC` payload.
fn cell_grid(field: &RawSubrecord<'_>) -> Result<CellGrid> {
    // Shipped cells can store the grid words without the optional quadrant word.
    let hidden_quadrants = if field.data.len() >= 12 {
        field.u32_at(8)?
    } else {
        0
    };

    Ok(CellGrid {
        x: field.i32_at(0)?,
        y: field.i32_at(4)?,
        hidden_quadrants,
    })
}

/// Reads three floats from a field at a byte offset.
fn vector3(field: &RawSubrecord<'_>, offset: usize) -> Result<Vector3> {
    Ok(Vector3 {
        x: field.f32_at(offset)?,
        y: field.f32_at(offset + 4)?,
        z: field.f32_at(offset + 8)?,
    })
}

/// Reads one RGBA colour from a water visual-data field.
fn water_color(field: &RawSubrecord<'_>, offset: usize) -> Result<WaterColor> {
    Ok(WaterColor {
        red: field.u8_at(offset)?,
        green: field.u8_at(offset + 1)?,
        blue: field.u8_at(offset + 2)?,
        alpha: field.u8_at(offset + 3)?,
    })
}

/// Reads the 24-byte `REFR` placement payload.
fn reference_placement(field: &RawSubrecord<'_>) -> Result<ReferencePlacement> {
    Ok(ReferencePlacement {
        position: vector3(field, 0)?,
        rotation: vector3(field, 12)?,
    })
}

/// Reads the 32-byte `XTEL` teleport payload.
fn reference_teleport(field: &RawSubrecord<'_>) -> Result<ReferenceTeleport> {
    Ok(ReferenceTeleport {
        door: field.form_id()?,
        position: vector3(field, 4)?,
        rotation: vector3(field, 16)?,
        flags: field.u32_at(28)?,
    })
}

/// Reads every placement in an `SCOL` part's `DATA` payload.
///
/// Each placement is 28 bytes: position, Euler rotation, scale. Older or
/// synthetic records may store only the 24-byte position and rotation.
fn collection_placements(field: &RawSubrecord<'_>) -> Result<Vec<CollectionPartPlacement>> {
    let stride = if field.data.len() % 28 == 0 { 28 } else { 24 };
    let mut placements = Vec::new();

    while placements.len() * stride < field.data.len() {
        let offset = placements.len() * stride;
        let position = vector3(field, offset)?;
        let rotation = Some(vector3(field, offset + 12)?);
        let scale = if stride == 28 {
            field.f32_at(offset + 24)?
        } else {
            1.0
        };

        placements.push(CollectionPartPlacement {
            position,
            rotation,
            scale,
        });
    }

    Ok(placements)
}

/// Reads the eight-byte `XESP` payload.
fn enable_parent(field: &RawSubrecord<'_>) -> Result<EnableParent> {
    Ok(EnableParent {
        form_id: field.form_id()?,
        flags: field.u8_at(4)?,
    })
}

/// Reads one eight-byte `BTXT` layer.
fn landscape_layer(field: &RawSubrecord<'_>) -> Result<LandscapeLayer> {
    Ok(LandscapeLayer {
        texture: field.form_id()?,
        quadrant: field.u8_at(4)?,
        layer: field.i16_at(6)?,
    })
}

/// Appends a `VTXT` payload to the alpha layer it follows.
fn append_weights(layer: &mut LandscapeAlphaLayer, field: &RawSubrecord<'_>) {
    if let Some(raw) = &mut layer.vertex_weights {
        raw.extend_from_slice(field.data);
    } else {
        layer.vertex_weights = Some(field.data.to_vec());
    }
}
