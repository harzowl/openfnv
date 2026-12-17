//! Retail distant-land material and shader specialization.

use core::marker::PhantomData;

use bevy::asset::{load_internal_asset, uuid::Uuid};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat};
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::{Shader, ShaderRef};

use crate::sky::material::sky_material_impl;

/// The compiled distant-land vertex and fragment shader.
const TERRAIN_LOD_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x7C3B_9E51_2A64_4F18_8D72_5B0E_1C4A_9F63),
    PhantomData,
);

/// Per-vertex geomorph height from the model's `NiAdditionalGeometryData`.
pub(crate) const ATTRIBUTE_MORPH_HEIGHT: MeshVertexAttribute =
    MeshVertexAttribute::new("TerrainLodMorphHeight", 990_412_772, VertexFormat::Float32);

/// Uniform values shared by every distant-land material instance.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub(crate) struct TerrainLodUniform {
    /// Global ambient light as normalized linear channels.
    pub(crate) ambient: Vec4,

    /// Directional sunlight as normalized linear channels.
    pub(crate) sunlight: Vec4,

    /// Unit direction toward the sun in game axes; `w` is unused.
    pub(crate) sun_direction: Vec4,

    /// `x` and `y` are the loaded cell range's centre in game axes, `z` its
    /// half extent less the retail inset and `w` the drop height.
    pub(crate) high_detail: Vec4,

    /// `x` is the geomorph factor, `y` and `z` the chunk's corner in its
    /// parent's texture and `w` the fade from parent to own textures.
    pub(crate) chunk: Vec4,
}

/// Distant-land terrain material using the retail LOD textures and shader.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct TerrainLodMaterial {
    /// Lighting, high-detail range and per-chunk morph/fade parameters.
    #[uniform(0)]
    uniform: TerrainLodUniform,

    /// Chunk diffuse map.
    #[texture(1)]
    #[sampler(2)]
    #[dependency]
    diffuse: Option<Handle<Image>>,

    /// Chunk world-space normal map.
    #[texture(3)]
    #[sampler(4)]
    #[dependency]
    normal: Option<Handle<Image>>,

    /// Shared distant-land noise map.
    #[texture(5)]
    #[sampler(6)]
    #[dependency]
    noise: Option<Handle<Image>>,

    /// Parent chunk diffuse map used while quarters fade in.
    #[texture(7)]
    #[sampler(8)]
    #[dependency]
    parent_diffuse: Option<Handle<Image>>,

    /// Parent chunk normal map used while quarters fade in.
    #[texture(9)]
    #[sampler(10)]
    #[dependency]
    parent_normal: Option<Handle<Image>>,
}

impl TerrainLodMaterial {
    /// Builds one distant-land material for a chunk.
    #[must_use]
    pub(crate) fn new(
        diffuse: Option<Handle<Image>>,
        normal: Option<Handle<Image>>,
        noise: Option<Handle<Image>>,
    ) -> Self {
        Self {
            uniform: TerrainLodUniform {
                ambient: Vec4::ZERO,
                sunlight: Vec4::ZERO,
                sun_direction: Vec4::new(0.0, 0.0, 1.0, 0.0),
                high_detail: Vec4::ZERO,
                chunk: Vec4::new(1.0, 0.0, 0.0, 1.0),
            },
            diffuse,
            normal,
            noise,
            parent_diffuse: None,
            parent_normal: None,
        }
    }

    /// Replaces the whole uniform block when its values changed.
    pub(crate) fn set_uniform(&mut self, uniform: TerrainLodUniform) {
        self.uniform = uniform;
    }

    /// Sets or clears the parent textures lent during a quarter fade.
    pub(crate) fn set_parent_textures(
        &mut self,
        diffuse: Option<Handle<Image>>,
        normal: Option<Handle<Image>>,
    ) {
        self.parent_diffuse = diffuse;
        self.parent_normal = normal;
    }

    /// Replaces the shared noise map handle.
    pub(crate) fn set_noise(&mut self, noise: Option<Handle<Image>>) {
        self.noise = noise;
    }

    /// Returns the current uniform block for change detection and tests.
    #[must_use]
    pub(crate) fn uniform(&self) -> TerrainLodUniform {
        self.uniform
    }
}

/// Specializes the distant-land vertex layout and pipeline state.
fn terrain_lod_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
    _key: MaterialPipelineKey<TerrainLodMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.vertex.buffers = vec![layout.0.get_layout(&[
        Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
        Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
        ATTRIBUTE_MORPH_HEIGHT.at_shader_location(3),
    ])?];

    Ok(())
}

/// Selects opaque terrain drawing.
fn terrain_lod_alpha(_material: &TerrainLodMaterial) -> AlphaMode {
    AlphaMode::Opaque
}

/// Returns zero depth bias; the high-detail vertex drop handles overlap.
fn terrain_lod_bias(_material: &TerrainLodMaterial) -> f32 {
    0.0
}

sky_material_impl!(
    TerrainLodMaterial,
    TERRAIN_LOD_SHADER_HANDLE.into(),
    TERRAIN_LOD_SHADER_HANDLE,
    terrain_lod_alpha,
    terrain_lod_bias,
    terrain_lod_specialize
);

/// Registers the distant-land material and its shader.
pub(crate) struct TerrainLodMaterialPlugin;

impl Plugin for TerrainLodMaterialPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            TERRAIN_LOD_SHADER_HANDLE,
            "land.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<TerrainLodMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_lod_material_uses_its_own_shader() {
        let ShaderRef::Handle(vertex) = TerrainLodMaterial::vertex_shader() else {
            panic!("terrain lod material must use a vertex shader");
        };
        let ShaderRef::Handle(fragment) = TerrainLodMaterial::fragment_shader() else {
            panic!("terrain lod material must use a fragment shader");
        };
        assert_eq!(vertex.id(), TERRAIN_LOD_SHADER_HANDLE.id());
        assert_eq!(fragment.id(), TERRAIN_LOD_SHADER_HANDLE.id());
    }

    #[test]
    fn material_carries_high_detail_morph_and_fade_values() {
        let mut material = TerrainLodMaterial::new(None, None, None);
        let uniform = TerrainLodUniform {
            ambient: Vec4::new(0.1, 0.2, 0.3, 0.0),
            sunlight: Vec4::new(0.4, 0.5, 0.6, 0.0),
            sun_direction: Vec4::new(0.0, 0.0, 1.0, 0.0),
            high_detail: Vec4::new(1.0, 2.0, 3.0, 230.0),
            chunk: Vec4::new(0.5, 0.5, 0.0, 0.25),
        };
        material.set_uniform(uniform);

        assert_eq!(material.uniform(), uniform);
    }

    #[test]
    fn shader_lowers_vertices_inside_the_high_detail_range() {
        let source = include_str!("land.wesl");
        assert!(source.contains("high_detail"));
        assert!(source.contains("position.y -= high_detail.w"));
        assert!(source.contains("mix(input.morph, position.y, land.chunk.x)"));
    }
}
