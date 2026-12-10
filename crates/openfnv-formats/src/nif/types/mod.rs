//! Bevy-free scene model produced by the NIF reader.

use std::collections::BTreeMap;

use super::error::NifWarning;
use super::math::{Aabb, Color, Tangent, Transform, Vector2, Vector3};

mod state;

pub use state::{
    AlphaFunction, AlphaMode, AlphaState, CompareFunction, CullMode, DepthState, DrawMode,
    ShadeMode, StencilState,
};

/// The raw value used for a null block reference.
pub(crate) const NULL_BLOCK_RAW: u32 = u32::MAX;

/// An index into a NIF block table.
///
/// References in the file use 32-bit values; `0xFFFFFFFF` is null and is
/// represented as `Option::None` in the scene model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId {
    index: u32,
}

impl BlockId {
    /// Wraps a raw block index.
    #[must_use]
    pub const fn from_raw(index: u32) -> Self {
        Self { index }
    }

    /// Returns the raw block index.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.index
    }
}

/// Identifies a mesh by the geometry-data block that owns it.
///
/// Shapes that reference the same data block receive the same ID, so the
/// engine can cache one GPU mesh per block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MeshId {
    block: BlockId,
}

impl MeshId {
    /// Builds an ID from its source data block.
    #[must_use]
    pub const fn new(block: BlockId) -> Self {
        Self { block }
    }

    /// Returns the geometry-data block.
    #[must_use]
    pub const fn block(self) -> BlockId {
        self.block
    }
}

/// Identifies a resolved material.
///
/// Shapes with the same inherited property set share one ID. The slot is
/// assigned in block order so the value is stable for a given file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterialId {
    slot: u32,
}

impl MaterialId {
    /// Builds an ID from its table slot.
    #[must_use]
    pub const fn from_slot(slot: u32) -> Self {
        Self { slot }
    }

    /// Returns the table slot.
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.slot
    }
}

/// The complete renderable scene extracted from a NIF.
#[derive(Debug, Clone, Default)]
pub struct NifScene {
    /// Footer roots in file order.
    pub roots: Vec<BlockId>,

    /// Group nodes keyed by block ID.
    pub nodes: BTreeMap<BlockId, NifNode>,

    /// Renderable shapes keyed by block ID.
    pub shapes: BTreeMap<BlockId, NifShape>,

    /// Geometry data keyed by shared mesh ID.
    pub meshes: BTreeMap<MeshId, NifMesh>,

    /// Resolved materials keyed by shared material ID.
    pub materials: BTreeMap<MaterialId, NifMaterial>,

    /// Per-block and per-shape problems that did not stop the parse.
    pub warnings: Vec<NifWarning>,
}

/// A scene-graph group node.
#[derive(Debug, Clone)]
pub struct NifNode {
    /// The NIF object name, or an empty string when the name is absent.
    pub name: String,

    /// The transform stored on this node.
    pub local_transform: Transform,

    /// The transform composed from this node and its ancestors.
    pub world_transform: Transform,

    /// Child node or shape blocks in file order.
    pub children: Vec<BlockId>,

    /// Attached property blocks in file order.
    pub properties: Vec<BlockId>,
}

/// One cell segment of a `BSSegmentedTriShape`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NifSegment {
    /// Segment flags.
    pub flags: u8,

    /// First index in the triangle index buffer.
    pub start: u32,

    /// Triangle count.
    pub count: u32,
}

/// A renderable geometry node.
#[derive(Debug, Clone)]
pub struct NifShape {
    /// The NIF object name, or an empty string when the name is absent.
    pub name: String,

    /// The transform stored on this shape.
    pub local_transform: Transform,

    /// The transform composed from this shape and its ancestors.
    pub world_transform: Transform,

    /// Geometry data, absent when the reference is missing or damaged.
    pub mesh: Option<MeshId>,

    /// Resolved material, absent when the shape has no shading properties.
    pub material: Option<MaterialId>,

    /// Attached property blocks in file order.
    pub properties: Vec<BlockId>,

    /// Whether the shape was authored with vertex colours.
    pub has_vertex_colors: bool,

    /// Cell segments for a `BSSegmentedTriShape`, empty otherwise.
    pub segments: Vec<NifSegment>,
}

/// Expanded triangle geometry for one data block.
#[derive(Debug, Clone, Default)]
pub struct NifMesh {
    /// Vertex positions in object space.
    pub positions: Vec<Vector3>,

    /// Per-vertex normals, either authored or computed.
    pub normals: Vec<Vector3>,

    /// Authored tangents and bitangents, empty when absent.
    pub tangents: Vec<Tangent>,

    /// First texture-coordinate set, empty when absent.
    pub uvs: Vec<Vector2>,

    /// Optional vertex colours.
    pub colors: Vec<Color>,

    /// Triangle indices widened to 32 bits.
    pub indices: Vec<u32>,

    /// Recomputed axis-aligned bounds.
    pub bounds: Aabb,
}

/// The effective material for a shape after inheritance.
#[derive(Debug, Clone)]
pub struct NifMaterial {
    /// Diffuse/base texture path.
    pub base_texture: Option<String>,

    /// Normal/gloss texture path.
    pub normal_texture: Option<String>,

    /// Glow texture path.
    pub glow_texture: Option<String>,

    /// Height/parallax texture path.
    pub height_texture: Option<String>,

    /// Environment texture path.
    pub environment_texture: Option<String>,

    /// Environment mask texture path.
    pub environment_mask_texture: Option<String>,

    /// Specular colour from `NiMaterialProperty`.
    pub specular_color: Vector3,

    /// Emissive colour from `NiMaterialProperty`.
    pub emissive_color: Vector3,

    /// Glossiness from `NiMaterialProperty`.
    pub glossiness: f32,

    /// Material alpha from `NiMaterialProperty`.
    pub alpha: f32,

    /// Emissive multiplier from `NiMaterialProperty`.
    pub emissive_multiplier: f32,

    /// First shader flag word.
    pub shader_flags: u32,

    /// Second shader flag word.
    pub shader_flags_2: u32,

    /// Whether the material is unlit.
    pub unlit: bool,

    /// Whether vertex colours are enabled by the shader.
    pub vertex_colors: bool,

    /// Alpha blending and testing state.
    pub alpha_state: AlphaState,

    /// Stencil and two-sided state.
    pub stencil_state: StencilState,

    /// Depth test and write state.
    pub depth_state: DepthState,

    /// Back-face culling mode.
    pub cull_mode: CullMode,

    /// Smooth or hard shading.
    pub shade_mode: ShadeMode,

    /// Whether specular response is enabled.
    pub specular_enabled: bool,
}

impl Default for NifMaterial {
    fn default() -> Self {
        Self {
            base_texture: None,
            normal_texture: None,
            glow_texture: None,
            height_texture: None,
            environment_texture: None,
            environment_mask_texture: None,
            specular_color: Vector3::new(1.0, 1.0, 1.0),
            emissive_color: Vector3::ZERO,
            glossiness: 10.0,
            alpha: 1.0,
            emissive_multiplier: 1.0,
            shader_flags: 0,
            shader_flags_2: 0,
            unlit: false,
            vertex_colors: false,
            alpha_state: AlphaState::default(),
            stencil_state: StencilState::default(),
            depth_state: DepthState::default(),
            cull_mode: CullMode::default(),
            shade_mode: ShadeMode::default(),
            specular_enabled: false,
        }
    }
}
