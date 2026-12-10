//! Resolves inherited properties into one effective material per shape.

use std::collections::BTreeMap;

use super::super::super::types::{
    AlphaState, BlockId, CullMode, DepthState, MaterialId, NifMaterial, NifScene, StencilState,
};
use super::{ParsedMaterialData, PropertySet};

/// Diffuse/base texture slot.
const SLOT_DIFFUSE: usize = 0;

/// Normal/gloss texture slot.
const SLOT_NORMAL: usize = 1;

/// Glow texture slot.
const SLOT_GLOW: usize = 2;

/// Height/parallax texture slot.
const SLOT_HEIGHT: usize = 3;

/// Environment texture slot.
const SLOT_ENVIRONMENT: usize = 4;

/// Environment mask texture slot.
const SLOT_ENVIRONMENT_MASK: usize = 5;

/// Shader flag bit 0: specular response is enabled.
const F3SF1_SPECULAR: u32 = 0x0000_0001;

/// Shader flag bit 31: depth test is enabled.
const F3SF1_ZBUFFER_TEST: u32 = 0x8000_0000;

/// Shader flag 2 bit 0: depth write is enabled.
const F3SF2_ZBUFFER_WRITE: u32 = 0x0000_0001;

/// Shader flag 2 bit 5: vertex colours are enabled.
const F3SF2_VERTEX_COLORS: u32 = 0x0000_0020;

/// Caches resolved materials and deduplicates identical property sets.
pub(crate) struct MaterialResolver<'a> {
    data: &'a ParsedMaterialData,
    index: BTreeMap<PropertySet, MaterialId>,
}

impl<'a> MaterialResolver<'a> {
    /// Builds a resolver over the parsed property blocks.
    pub(crate) fn new(data: &'a ParsedMaterialData) -> Self {
        Self {
            data,
            index: BTreeMap::new(),
        }
    }

    /// Resolves the property set to a shared material ID.
    pub(crate) fn resolve(&mut self, set: &PropertySet, scene: &mut NifScene) -> MaterialId {
        if let Some(id) = self.index.get(set) {
            return *id;
        }

        let id = MaterialId::from_slot(self.index.len() as u32);
        let material = self.build(set);
        scene.materials.insert(id, material);
        self.index.insert(set.clone(), id);

        id
    }

    /// Builds one material from its inherited properties.
    fn build(&self, set: &PropertySet) -> NifMaterial {
        let mut material = NifMaterial::default();
        let has_shader = self.apply_shader(set, &mut material);

        self.apply_texturing(set, &mut material);
        self.apply_surface(set, &mut material);
        self.apply_states(set, &mut material, has_shader);

        material
    }

    /// Applies the Bethesda shader path.
    fn apply_shader(&self, set: &PropertySet, material: &mut NifMaterial) -> bool {
        if let Some(data) = set
            .shader_no_lighting
            .and_then(|block| self.data.shader_no_lighting.get(&block))
        {
            material.unlit = true;
            material.base_texture = data.file_name.clone();
            material.shader_flags = data.flags;
            material.shader_flags_2 = data.flags_2;
            return true;
        }

        let Some(data) = set
            .shader_pp
            .and_then(|block| self.data.shader_pp.get(&block))
        else {
            return false;
        };

        material.shader_flags = data.flags;
        material.shader_flags_2 = data.flags_2;
        self.apply_texture_set(data.texture_set, material);

        true
    }

    /// Copies the six slots of a `BSShaderTextureSet`.
    fn apply_texture_set(&self, block: Option<BlockId>, material: &mut NifMaterial) {
        let Some(paths) = block.and_then(|block| self.data.texture_sets.get(&block)) else {
            return;
        };

        material.base_texture = slot(paths, SLOT_DIFFUSE);
        material.normal_texture = slot(paths, SLOT_NORMAL);
        material.glow_texture = slot(paths, SLOT_GLOW);
        material.height_texture = slot(paths, SLOT_HEIGHT);
        material.environment_texture = slot(paths, SLOT_ENVIRONMENT);
        material.environment_mask_texture = slot(paths, SLOT_ENVIRONMENT_MASK);
    }

    /// Applies the legacy `NiTexturingProperty` fallback.
    fn apply_texturing(&self, set: &PropertySet, material: &mut NifMaterial) {
        if material.base_texture.is_some() || material.normal_texture.is_some() {
            return;
        }

        let Some(maps) = set
            .texturing
            .and_then(|block| self.data.texturing_properties.get(&block))
        else {
            return;
        };

        material.base_texture = self.texture(maps.base);
        material.normal_texture = self.texture(maps.normal);
        material.glow_texture = self.texture(maps.glow);
        material.height_texture = self.texture(maps.height);
    }

    /// Applies `NiMaterialProperty` values.
    fn apply_surface(&self, set: &PropertySet, material: &mut NifMaterial) {
        let Some(data) = set
            .material
            .and_then(|block| self.data.material_properties.get(&block))
        else {
            return;
        };

        material.specular_color = data.specular;
        material.emissive_color = data.emissive;
        material.glossiness = data.glossiness;
        material.alpha = data.alpha;
        material.emissive_multiplier = data.emissive_multiplier;
    }

    /// Applies alpha, stencil, depth, shade, and specular properties.
    fn apply_states(&self, set: &PropertySet, material: &mut NifMaterial, has_shader: bool) {
        material.alpha_state = self.alpha(set);
        material.stencil_state = self.stencil(set);
        material.depth_state = self.depth(set, material, has_shader);
        material.cull_mode = CullMode::from_draw_mode(material.stencil_state.draw_mode);
        material.shade_mode = set
            .shade
            .and_then(|block| self.data.shade.get(&block))
            .copied()
            .unwrap_or_default();
        material.specular_enabled = self.specular(set, material.shader_flags);
        material.vertex_colors = material.shader_flags_2 & F3SF2_VERTEX_COLORS != 0;
    }

    /// Returns the alpha state or the opaque default.
    fn alpha(&self, set: &PropertySet) -> AlphaState {
        set.alpha
            .and_then(|block| self.data.alpha.get(&block))
            .copied()
            .unwrap_or_default()
    }

    /// Returns the stencil state or the single-sided default.
    fn stencil(&self, set: &PropertySet) -> StencilState {
        set.stencil
            .and_then(|block| self.data.stencil.get(&block))
            .copied()
            .unwrap_or_default()
    }

    /// Returns the depth state, preferring `NiZBufferProperty`.
    fn depth(&self, set: &PropertySet, material: &NifMaterial, has_shader: bool) -> DepthState {
        if let Some(state) = set.zbuffer.and_then(|block| self.data.depth.get(&block)) {
            return *state;
        }

        let mut state = DepthState::default();

        if has_shader {
            state.test = material.shader_flags & F3SF1_ZBUFFER_TEST != 0;
            state.write = material.shader_flags_2 & F3SF2_ZBUFFER_WRITE != 0;
        }

        state
    }

    /// Resolves a source-texture block to its path.
    fn texture(&self, block: Option<BlockId>) -> Option<String> {
        let block = block?;
        self.data
            .source_textures
            .get(&block)
            .filter(|path| !path.is_empty())
            .cloned()
    }

    /// Returns whether specular is enabled by the property or shader flag.
    fn specular(&self, set: &PropertySet, shader_flags: u32) -> bool {
        set.specular
            .and_then(|block| self.data.specular.get(&block))
            .copied()
            .unwrap_or(shader_flags & F3SF1_SPECULAR != 0)
    }
}

/// Returns a non-empty texture path at a slot.
fn slot(paths: &[String], index: usize) -> Option<String> {
    paths.get(index).filter(|path| !path.is_empty()).cloned()
}
