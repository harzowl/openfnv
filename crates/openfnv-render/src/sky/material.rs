//! Shared imports and trait defaults for sky materials.

pub(crate) use bevy::asset::{load_internal_asset, uuid::Uuid};
pub(crate) use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
pub(crate) use bevy::prelude::*;
pub(crate) use bevy::render::mesh::MeshVertexBufferLayoutRef;
pub(crate) use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
pub(crate) use bevy::shader::{Shader, ShaderRef};

/// Implements the shared no-prepass sky material trait.
macro_rules! sky_material_impl {
    ($material:ty, $vertex:expr, $shader:ident, $alpha:ident, $bias:ident, $specialize:ident) => {
        impl Material for $material {
            fn vertex_shader() -> ShaderRef {
                $vertex
            }

            fn fragment_shader() -> ShaderRef {
                $shader.into()
            }

            fn alpha_mode(&self) -> AlphaMode {
                $alpha(self)
            }

            fn depth_bias(&self) -> f32 {
                $bias(self)
            }

            fn enable_prepass() -> bool {
                false
            }

            fn enable_shadows() -> bool {
                false
            }

            fn enable_oit() -> bool {
                false
            }

            fn specialize(
                pipeline: &MaterialPipeline,
                descriptor: &mut RenderPipelineDescriptor,
                layout: &MeshVertexBufferLayoutRef,
                key: MaterialPipelineKey<Self>,
            ) -> Result<(), SpecializedMeshPipelineError> {
                $specialize(pipeline, descriptor, layout, key)
            }
        }
    };
}

pub(crate) use sky_material_impl;
