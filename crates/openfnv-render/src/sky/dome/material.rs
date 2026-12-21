//! Shared imports and trait defaults for sky materials.

pub(crate) use core::marker::PhantomData;

pub(crate) use bevy::asset::{load_internal_asset, uuid::Uuid};
pub(crate) use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
pub(crate) use bevy::prelude::*;
pub(crate) use bevy::render::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat};
pub(crate) use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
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

/// Transparent phase sort bias for one sky material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkyDepthBias {
    /// Bias applied to the transparent phase sort key.
    bias: f32,
}

impl SkyDepthBias {
    /// Builds a sky sort bias from its numeric value.
    #[must_use]
    pub(crate) const fn new(bias: f32) -> Self {
        Self { bias }
    }

    /// Returns the numeric transparent sort bias.
    #[must_use]
    pub(crate) const fn value(self) -> f32 {
        self.bias
    }
}

/// Specializes a vertex layout from an explicit list of shader attributes.
pub(crate) fn specialize_layout(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
    attributes: &[bevy::render::mesh::VertexAttributeDescriptor],
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.vertex.buffers = vec![layout.0.get_layout(attributes)?];

    Ok(())
}

/// Implements a sky material whose specialization uses a fixed attribute list.
macro_rules! sky_material_layout_impl {
    ($material:ty, $vertex:expr, $shader:ident, $alpha:ident, $bias:ident, [$($attribute:expr),+ $(,)?]) => {
        fn specialize_vertex_layout(
            _pipeline: &MaterialPipeline,
            descriptor: &mut RenderPipelineDescriptor,
            layout: &MeshVertexBufferLayoutRef,
            _key: MaterialPipelineKey<$material>,
        ) -> Result<(), SpecializedMeshPipelineError> {
            $crate::sky::dome::material::specialize_layout(descriptor, layout, &[$($attribute),+])
        }

        sky_material_impl!(
            $material,
            $vertex,
            $shader,
            $alpha,
            $bias,
            specialize_vertex_layout
        );
    };
}

pub(crate) use sky_material_layout_impl;

/// Makes a sky pipeline depth-test every fragment at the far plane.
///
/// Sky shaders write `frag_depth = 0.0` and use `GreaterEqual`, so any opaque
/// terrain or world geometry already in the depth buffer wins regardless of
/// where the dome surface intersects the view ray.
pub(crate) fn far_plane_depth(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(depth_stencil) = descriptor.depth_stencil.as_mut() {
        depth_stencil.depth_compare = Some(CompareFunction::GreaterEqual);
        depth_stencil.bias.constant = 0;
        depth_stencil.bias.slope_scale = 0.0;
        depth_stencil.bias.clamp = 0.0;
    }
}

/// Registers one internal material shader and its material pipeline plugin.
macro_rules! register_material_plugin {
    ($app:ident, $material:ty, $handle:ident, $path:literal) => {{
        bevy::asset::load_internal_asset!(
            $app,
            $handle,
            $path,
            $crate::sky::dome::material::Shader::from_wesl
        );
        $app.add_plugins($crate::sky::dome::material::MaterialPlugin::<$material>::default());
    }};
}

pub(crate) use register_material_plugin;
