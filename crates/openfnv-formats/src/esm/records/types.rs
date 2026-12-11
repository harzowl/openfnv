//! Typed record and field values exposed by the first slice.

use crate::FormId;

use super::super::error::Result as FormatResult;
use super::super::game_string::GameString;
use super::super::signature::{RecordFlags, Signature};
use super::Ingestible;
use super::fields::FieldSet;

/// A three-component game-space vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    /// The X component.
    pub x: f32,

    /// The Y component.
    pub y: f32,

    /// The Z component, up in Gamebryo coordinates.
    pub z: f32,
}

/// An `OBND` object-bounds box in game units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectBounds {
    /// The minimum corner.
    pub min: Vector3,

    /// The maximum corner.
    pub max: Vector3,
}

impl ObjectBounds {
    /// Returns the box size on each axis.
    #[must_use]
    pub fn size(&self) -> Vector3 {
        Vector3 {
            x: self.max.x - self.min.x,
            y: self.max.y - self.min.y,
            z: self.max.z - self.min.z,
        }
    }
}

/// A reference's position and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReferencePlacement {
    /// Position in world or cell space.
    pub position: Vector3,

    /// Rotation in radians.
    pub rotation: Vector3,
}

/// A static-collection part's local placement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollectionPartPlacement {
    /// Position relative to the collection origin.
    pub position: Vector3,

    /// Rotation when the record stores one.
    pub rotation: Option<Vector3>,

    /// Uniform scale.
    pub scale: f32,
}

/// A reference's enable parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnableParent {
    /// The parent reference.
    pub form_id: FormId,

    /// The raw enable flags.
    pub flags: u8,
}

/// A `WRLD` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Worldspace {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The first byte of the `DATA` flags field.
    pub data_flags: Option<u8>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The parent worldspace from `WNAM`.
    pub parent: Option<FormId>,

    /// The parent-use flags from `PNAM`.
    pub parent_flags: Option<u16>,

    /// The water type from `NAM2`.
    pub water_type: Option<FormId>,

    /// The LOD water type from `NAM3`.
    pub lod_water_type: Option<FormId>,

    /// The LOD water height from `NAM4`.
    pub lod_water_height: Option<f32>,

    /// The default land height from `DNAM`.
    pub default_land_height: Option<f32>,

    /// The default water height from `DNAM`.
    pub default_water_height: Option<f32>,

    /// The climate from `CNAM`.
    pub climate: Option<FormId>,
}

/// A `CELL` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The exterior grid coordinates when `XCLC` is present.
    pub grid: Option<CellGrid>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The `DATA` flags byte.
    pub data_flags: Option<u8>,

    /// The water height from `XCLW`.
    pub water_height: Option<f32>,

    /// The water type from `XCWT`.
    pub water_type: Option<FormId>,

    /// The encounter zone from `XEZN`.
    pub encounter_zone: Option<FormId>,
}

impl Cell {
    /// Returns whether `DATA` bit 0 marks the cell as interior.
    #[must_use]
    pub fn is_interior(&self) -> Option<bool> {
        self.data_flags.map(|flags| flags & CELL_INTERIOR != 0)
    }

    /// Returns whether `DATA` bit 1 marks the cell as having water.
    #[must_use]
    pub fn has_water(&self) -> bool {
        self.data_flags
            .is_some_and(|flags| flags & CELL_HAS_WATER != 0)
    }

    /// Returns whether `DATA` bit 3 disables LOD water.
    #[must_use]
    pub fn no_lod_water(&self) -> bool {
        self.data_flags
            .is_some_and(|flags| flags & CELL_NO_LOD_WATER != 0)
    }
}

/// The `CELL` data flag that marks an interior cell.
const CELL_INTERIOR: u8 = 0x0000_0001;

/// The `CELL` data flag that marks a cell as having water.
const CELL_HAS_WATER: u8 = 0x0000_0002;

/// The `CELL` data flag that disables LOD water.
const CELL_NO_LOD_WATER: u8 = 0x0000_0008;

/// The `WRLD` data flag that disables LOD water.
pub const WRLD_NO_LOD_WATER: u8 = 0x0010;

/// The parent-worldspace flag that inherits water data.
pub const PARENT_USE_WATER_DATA: u16 = 0x0008;

/// An exterior cell's grid coordinates and hidden-quadrant flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellGrid {
    /// Grid X.
    pub x: i32,

    /// Grid Y.
    pub y: i32,

    /// The low four bits hide individual landscape quadrants.
    pub hidden_quadrants: u32,
}

/// The `LAND` presence flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LandscapeData {
    raw: u32,
}

impl LandscapeData {
    /// The presence bit for height and normal data.
    const HEIGHTS: u32 = 0x0000_0001;

    /// The presence bit for vertex colours.
    const COLORS: u32 = 0x0000_0002;

    /// The presence bit for texture layers.
    const TEXTURES: u32 = 0x0000_0004;

    /// Wraps the raw presence field.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the raw presence field.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns whether height and normal data are present.
    #[must_use]
    pub const fn has_heights(self) -> bool {
        self.raw & Self::HEIGHTS != 0
    }

    /// Returns whether vertex colours are present.
    #[must_use]
    pub const fn has_colors(self) -> bool {
        self.raw & Self::COLORS != 0
    }

    /// Returns whether texture layers are present.
    #[must_use]
    pub const fn has_textures(self) -> bool {
        self.raw & Self::TEXTURES != 0
    }
}

/// A `LAND` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Landscape {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The `DATA` presence field.
    pub data: LandscapeData,

    /// Raw `VHGT` bytes; height decoding belongs to the terrain parser.
    pub vertex_heights: Option<Vec<u8>>,

    /// Raw `VNML` bytes; normal decoding belongs to the terrain parser.
    pub vertex_normals: Option<Vec<u8>>,

    /// Raw `VCLR` bytes; colour decoding belongs to the terrain parser.
    pub vertex_colors: Option<Vec<u8>>,

    /// The `BTXT` base layers.
    pub base_textures: Vec<LandscapeLayer>,

    /// The `ATXT` alpha layers with the `VTXT` weights that follow each one.
    pub alpha_layers: Vec<LandscapeAlphaLayer>,
}

/// One `BTXT` base landscape layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandscapeLayer {
    /// The `LTEX` record that supplies the texture.
    pub texture: FormId,

    /// The quadrant the layer belongs to.
    pub quadrant: u8,

    /// The layer number.
    pub layer: i16,
}

/// One `ATXT` alpha layer and its raw `VTXT` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandscapeAlphaLayer {
    /// The `ATXT` header.
    pub texture: LandscapeLayer,

    /// Raw `VTXT` bytes that followed this header, when present.
    pub vertex_weights: Option<Vec<u8>>,
}

/// A `REFR` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The base object this reference places.
    pub base: Option<FormId>,

    /// Position and rotation from `DATA`.
    pub placement: Option<ReferencePlacement>,

    /// Uniform scale from `XSCL`.
    pub scale: Option<f32>,

    /// The enable parent from `XESP`.
    pub enable_parent: Option<EnableParent>,

    /// The teleport destination from `XTEL`.
    pub teleport: Option<ReferenceTeleport>,

    /// The map marker from `XMRK`.
    pub map_marker: Option<MapMarker>,

    /// The map-marker reveal radius from `XRDS`.
    pub marker_radius: Option<f32>,
}

/// A map marker attached to a reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapMarker {
    /// The raw marker flags.
    pub flags: u8,

    /// The marker's display name.
    pub name: Option<GameString>,

    /// The marker type from `TNAM`.
    pub marker_type: u16,
}

/// A reference's teleport destination.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReferenceTeleport {
    /// The destination door reference in the source plugin's FormID space.
    pub door: FormId,

    /// Arrival position in the destination cell.
    pub position: Vector3,

    /// Arrival rotation in radians.
    pub rotation: Vector3,

    /// Teleport flags.
    pub flags: u32,
}

/// A `STAT` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Static {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The model path from `MODL`.
    pub model: Option<GameString>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,
}

/// A model-bearing base record used only for its `MODL` path.
///
/// Doors, furniture, containers, activators, terminals and items are rendered
/// as static models until their interaction systems land. The record keeps the
/// signature so the caller can distinguish them.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRecord {
    /// The record signature.
    pub signature: Signature,

    /// The file-local FormID.
    pub form_id: FormId,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The display name from `FULL`, when present.
    pub full_name: Option<GameString>,

    /// The model path from the first `MODL`.
    pub model: Option<GameString>,

    /// The `OBND` bounds, in game units.
    pub object_bounds: Option<ObjectBounds>,

    /// Unit weight from the base data, when present.
    pub weight: Option<f32>,

    /// Damage threshold from `ARMO` `DNAM`.
    pub damage_threshold: Option<f32>,

    /// Damage resistance from `ARMO` `DNAM`, as a fraction.
    pub damage_resistance: Option<f32>,

    /// `ALCH` effect data.
    pub ingestible: Option<Ingestible>,

    /// `AMMO` short label from `QNAM`.
    pub abbreviation: Option<GameString>,

    /// `AMMO` effect references from `RCIL`.
    pub ammo_effects: Vec<FormId>,
}

/// Returns the unit weight from an item base's data subrecord.
pub(super) fn item_weight(
    fields: &FieldSet<'_>,
    signature: Signature,
) -> FormatResult<Option<f32>> {
    let (subrecord, offset) = match signature {
        Signature::MISC => (Signature::DATA, 4),
        Signature::ARMO => (Signature::DATA, 8),
        Signature::ALCH | Signature::INGR => (Signature::DATA, 0),
        Signature::KEYM => (Signature::DATA, 4),
        Signature::BOOK => (Signature::DATA, 6),
        Signature::AMMO => (Signature::DAT2, 8),
        _ => return Ok(None),
    };
    let Some(field) = fields.first(subrecord) else {
        return Ok(None);
    };

    if field.data.len() < offset + 4 {
        return Ok(None);
    }

    Ok(Some(field.f32_at(offset)?))
}

/// An `MSTT` record, treated as a static mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct MovableStatic {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The first byte of the `DATA` behaviour field.
    pub data_flags: Option<u8>,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The model path from `MODL`.
    pub model: Option<GameString>,
}

/// A `SCOL` record: a list of static placements.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticCollection {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The parts, in file order.
    pub parts: Vec<StaticCollectionPart>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,
}

/// One static placed by a collection.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticCollectionPart {
    /// The base `STAT` FormID.
    pub form_id: FormId,

    /// Every placement of this part.
    pub placements: Vec<CollectionPartPlacement>,
}

/// An `LTEX` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandscapeTexture {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The `TXST` texture set referenced by `TNAM`.
    pub texture_set: Option<FormId>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,
}

/// A `TXST` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureSet {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The base image path from `TX00`.
    pub base_image: Option<GameString>,

    /// The normal or specular image path from `TX01`.
    pub normal_map: Option<GameString>,

    /// The raw record flags.
    pub flags: RecordFlags,

    /// The editor identifier.
    pub editor_id: Option<GameString>,
}
