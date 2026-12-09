//! Material property parsing and inheritance resolution.

mod parse;
mod resolve;

use std::collections::BTreeMap;

use super::super::math::Vector3;
use super::super::types::{AlphaState, BlockId, DepthState, ShadeMode, StencilState};

pub(crate) use parse::{
    alpha, material_property, no_lighting, shade, shader_pp, source_texture, specular, stencil,
    texture_set, texturing_property, zbuffer,
};
pub(crate) use resolve::MaterialResolver;

/// Parsed surface colours from `NiMaterialProperty`.
pub(crate) struct MaterialPropertyData {
    /// Specular colour.
    pub(crate) specular: Vector3,

    /// Emissive colour.
    pub(crate) emissive: Vector3,

    /// Glossiness.
    pub(crate) glossiness: f32,

    /// Material alpha.
    pub(crate) alpha: f32,

    /// Emissive multiplier.
    pub(crate) emissive_multiplier: f32,
}

/// Parsed maps from `NiTexturingProperty`.
pub(crate) struct TextureMaps {
    /// Base map source texture.
    pub(crate) base: Option<BlockId>,

    /// Normal map source texture.
    pub(crate) normal: Option<BlockId>,

    /// Glow map source texture.
    pub(crate) glow: Option<BlockId>,

    /// Height or bump map source texture.
    pub(crate) height: Option<BlockId>,
}

/// Parsed values from `BSShaderPPLightingProperty`.
pub(crate) struct ShaderLightingData {
    /// First shader flag word.
    pub(crate) flags: u32,

    /// Second shader flag word.
    pub(crate) flags_2: u32,

    /// Referenced texture set.
    pub(crate) texture_set: Option<BlockId>,
}

/// Parsed values from `BSShaderNoLightingProperty`.
pub(crate) struct NoLightingData {
    /// The length-prefixed texture name.
    pub(crate) file_name: Option<String>,

    /// First shader flag word.
    pub(crate) flags: u32,

    /// Second shader flag word.
    pub(crate) flags_2: u32,
}

/// Every property block the material pass can encounter.
#[derive(Default)]
pub(crate) struct ParsedMaterialData {
    /// `NiMaterialProperty` values.
    pub(crate) material_properties: BTreeMap<BlockId, MaterialPropertyData>,

    /// `NiTexturingProperty` maps.
    pub(crate) texturing_properties: BTreeMap<BlockId, TextureMaps>,

    /// `BSShaderPPLightingProperty` values.
    pub(crate) shader_pp: BTreeMap<BlockId, ShaderLightingData>,

    /// `BSShaderNoLightingProperty` values.
    pub(crate) shader_no_lighting: BTreeMap<BlockId, NoLightingData>,

    /// `BSShaderTextureSet` paths.
    pub(crate) texture_sets: BTreeMap<BlockId, Vec<String>>,

    /// `NiSourceTexture` paths.
    pub(crate) source_textures: BTreeMap<BlockId, String>,

    /// `NiAlphaProperty` state.
    pub(crate) alpha: BTreeMap<BlockId, AlphaState>,

    /// `NiStencilProperty` state.
    pub(crate) stencil: BTreeMap<BlockId, StencilState>,

    /// `NiZBufferProperty` state.
    pub(crate) depth: BTreeMap<BlockId, DepthState>,

    /// `NiShadeProperty` mode.
    pub(crate) shade: BTreeMap<BlockId, ShadeMode>,

    /// `NiSpecularProperty` enabled flag.
    pub(crate) specular: BTreeMap<BlockId, bool>,
}

/// The nearest property of each type for one scene object.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PropertySet {
    /// `BSShaderPPLightingProperty`.
    pub(crate) shader_pp: Option<BlockId>,

    /// `BSShaderNoLightingProperty`.
    pub(crate) shader_no_lighting: Option<BlockId>,

    /// `NiMaterialProperty`.
    pub(crate) material: Option<BlockId>,

    /// `NiTexturingProperty`.
    pub(crate) texturing: Option<BlockId>,

    /// `NiAlphaProperty`.
    pub(crate) alpha: Option<BlockId>,

    /// `NiStencilProperty`.
    pub(crate) stencil: Option<BlockId>,

    /// `NiCullingProperty`.
    pub(crate) culling: Option<BlockId>,

    /// `NiSpecularProperty`.
    pub(crate) specular: Option<BlockId>,

    /// `NiShadeProperty`.
    pub(crate) shade: Option<BlockId>,

    /// `NiZBufferProperty`.
    pub(crate) zbuffer: Option<BlockId>,

    /// `NiWireframeProperty`.
    pub(crate) wireframe: Option<BlockId>,
}
