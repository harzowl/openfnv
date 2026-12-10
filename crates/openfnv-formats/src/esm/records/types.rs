//! Typed record and field values exposed by the first slice.

use crate::FormId;

use super::super::game_string::GameString;
use super::super::signature::{RecordFlags, Signature};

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

/// An RGBA colour from a water record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterColor {
    /// Red channel.
    pub red: u8,

    /// Green channel.
    pub green: u8,

    /// Blue channel.
    pub blue: u8,

    /// Alpha channel.
    pub alpha: u8,
}

impl WaterColor {
    /// The fallback shallow colour.
    pub const DEFAULT_SHALLOW: Self = Self {
        red: 40,
        green: 80,
        blue: 120,
        alpha: 255,
    };

    /// The fallback deep colour.
    pub const DEFAULT_DEEP: Self = Self {
        red: 20,
        green: 48,
        blue: 80,
        alpha: 255,
    };

    /// The fallback reflection colour.
    pub const DEFAULT_REFLECTION: Self = Self {
        red: 16,
        green: 32,
        blue: 48,
        alpha: 255,
    };
}

/// A `WATR` water type.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterType {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The opacity byte from `ANAM`.
    pub opacity: u8,

    /// The flags byte from `FNAM`.
    pub flags: u8,

    /// The damage per second from `DATA`.
    pub damage: u16,

    /// The shallow colour.
    pub shallow: WaterColor,

    /// The deep colour.
    pub deep: WaterColor,

    /// The reflection colour.
    pub reflection: WaterColor,

    /// Above-water fog near distance.
    pub fog_near: f32,

    /// Above-water fog far distance.
    pub fog_far: f32,

    /// Above-water fog amount.
    pub fog_amount: f32,
}

impl WaterType {
    /// Returns the fallback water type used when no `WATR` resolves.
    #[must_use]
    pub fn fallback() -> Self {
        Self {
            form_id: FormId::from_raw(0),
            editor_id: None,
            opacity: 128,
            flags: 0,
            damage: 0,
            shallow: WaterColor::DEFAULT_SHALLOW,
            deep: WaterColor::DEFAULT_DEEP,
            reflection: WaterColor::DEFAULT_REFLECTION,
            fog_near: 0.0,
            fog_far: 0.0,
            fog_amount: 0.0,
        }
    }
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

    /// The model path from `MODL`.
    pub model: Option<GameString>,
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
