//! Scene material with Gamebryo-style transparency multisampling.
//!
//! The retail renderer replaces the alpha test with alpha-to-coverage when
//! transparency multisampling is active. Bevy's built-in alpha-to-coverage
//! path sharpens alpha around the material cutoff, while the retail
//! Direct3D 9 path takes coverage directly from the fragment alpha and drops
//! materials whose comparison function would fail. This wrapper keeps the
//! standard material bind group and selects that branch in a small shader.

use core::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use bevy::asset::{UntypedAssetId, VisitAssetDependencies, load_internal_asset};
use bevy::material::OpaqueRendererMethod;
use bevy::pbr::{
    Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin, StandardMaterial,
};
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindlessDescriptor,
    BindlessSlabResourceLimit, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::renderer::RenderDevice;
use bevy::shader::{Shader, ShaderRef};

use crate::state::Compare;

/// The compiled scene-material shader.
pub(crate) const WORLD_MATERIAL_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x3B6D_4E1A_7C92_4F08_9A15_2D3E_6B74_8C50),
    PhantomData,
);

/// How a world material uses MSAA coverage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Reflect)]
pub(crate) enum CoverageMode {
    /// The regular alpha path from the inner standard material.
    #[default]
    Off,

    /// Alpha-to-coverage from the fragment alpha.
    Alpha,

    /// Alpha-to-coverage with no samples covered.
    Discard,
}

/// The NIF alpha behavior that determines pipeline state and shader branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorldAlphaPolicy {
    /// Whether surviving fragments blend with their output alpha.
    pub(crate) blend: bool,

    /// Comparison used by the NIF alpha test, when enabled.
    pub(crate) alpha_test: Option<Compare>,

    /// Coverage behavior allowed for this material by its NIF state.
    pub(crate) coverage: CoverageMode,
}

/// Data carried by the material specialization key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WorldMaterialKey {
    /// Key for the inner standard material's bind group and texture flags.
    base: <StandardMaterial as AsBindGroup>::Data,

    /// Whether surviving fragments blend with their output alpha.
    blend: bool,

    /// Comparison used by the NIF alpha test, when enabled.
    alpha_test: Option<Compare>,

    /// Coverage mode currently enabled by renderer settings.
    coverage: CoverageMode,
}

/// A converted world material.
///
/// The wrapper selects the MSAA coverage pipeline without changing the inner
/// material's alpha mode, so the standard material uniform still carries the
/// NIF state and bindless batching keeps its standard bind group.
#[derive(Clone, Debug, Reflect)]
pub(crate) struct WorldMaterial {
    /// The standard PBR material and its bind group.
    base: StandardMaterial,

    /// Whether surviving fragments blend with their output alpha.
    blend: bool,

    /// Comparison used by the NIF alpha test, when enabled.
    #[reflect(ignore)]
    alpha_test: Option<Compare>,

    /// Coverage behavior allowed for this material by its NIF state.
    coverage_policy: CoverageMode,

    /// Coverage mode currently enabled by renderer settings.
    coverage: CoverageMode,
}

impl WorldMaterial {
    /// Wraps a standard material with its alpha and coverage behavior.
    #[must_use]
    pub(crate) fn new(base: StandardMaterial, policy: WorldAlphaPolicy) -> Self {
        Self {
            base,
            blend: policy.blend,
            alpha_test: policy.alpha_test,
            coverage_policy: policy.coverage,
            coverage: CoverageMode::Off,
        }
    }

    /// Applies the current transparency multisampling setting.
    pub(crate) fn set_coverage_enabled(&mut self, enabled: bool) {
        let coverage = if enabled {
            self.coverage_policy
        } else {
            CoverageMode::Off
        };

        if self.coverage == coverage {
            return;
        }

        self.coverage = coverage;
    }

    /// Returns the inner standard material.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn base(&self) -> &StandardMaterial {
        &self.base
    }

    /// Returns the inner standard material for mutation.
    pub(crate) fn base_mut(&mut self) -> &mut StandardMaterial {
        &mut self.base
    }

    /// Returns the coverage mode selected by the renderer settings.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn coverage(&self) -> CoverageMode {
        self.coverage
    }

    /// Returns whether this material uses transparency multisampling.
    fn uses_coverage(&self) -> bool {
        self.coverage != CoverageMode::Off
    }

    /// Returns the key bits that drive shader branches for this material.
    fn key(&self) -> WorldMaterialKey {
        WorldMaterialKey {
            base: self.base.bind_group_data(),
            blend: self.blend,
            alpha_test: self.alpha_test,
            coverage: self.coverage,
        }
    }
}

impl VisitAssetDependencies for WorldMaterial {
    fn visit_dependencies(&self, visit: &mut impl FnMut(UntypedAssetId)) {
        self.base.visit_dependencies(visit);
    }
}

impl Asset for WorldMaterial {}

impl AsBindGroup for WorldMaterial {
    type Data = WorldMaterialKey;
    type Param = <StandardMaterial as AsBindGroup>::Param;

    fn bindless_slot_count() -> Option<BindlessSlabResourceLimit> {
        <StandardMaterial as AsBindGroup>::bindless_slot_count()
    }

    fn bindless_supported(render_device: &RenderDevice) -> bool {
        <StandardMaterial as AsBindGroup>::bindless_supported(render_device)
    }

    fn label() -> &'static str {
        <StandardMaterial as AsBindGroup>::label()
    }

    fn bind_group_data(&self) -> Self::Data {
        self.key()
    }

    fn build_bind_group(
        &self,
        layout: &BindGroupLayout,
        render_device: &RenderDevice,
        param: &mut bevy::ecs::system::SystemParamItem<'_, '_, Self::Param>,
        force_non_bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        self.base
            .build_bind_group(layout, render_device, param, force_non_bindless, output)
    }

    fn bind_group_layout_entries(
        render_device: &RenderDevice,
        force_non_bindless: bool,
    ) -> Vec<bevy::render::render_resource::BindGroupLayoutEntry> {
        <StandardMaterial as AsBindGroup>::bind_group_layout_entries(
            render_device,
            force_non_bindless,
        )
    }

    fn bindless_descriptor() -> Option<BindlessDescriptor> {
        <StandardMaterial as AsBindGroup>::bindless_descriptor()
    }
}

impl Material for WorldMaterial {
    fn vertex_shader() -> ShaderRef {
        WORLD_MATERIAL_SHADER_HANDLE.into()
    }

    fn fragment_shader() -> ShaderRef {
        WORLD_MATERIAL_SHADER_HANDLE.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.blend {
            return AlphaMode::Blend;
        }

        if self.uses_coverage() {
            AlphaMode::AlphaToCoverage
        } else {
            self.base.alpha_mode
        }
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        self.base.opaque_render_method()
    }

    fn depth_bias(&self) -> f32 {
        self.base.depth_bias()
    }

    fn reads_view_transmission_texture(&self) -> bool {
        self.base.reads_view_transmission_texture()
    }

    fn enable_prepass() -> bool {
        <StandardMaterial as Material>::enable_prepass()
    }

    fn enable_shadows() -> bool {
        <StandardMaterial as Material>::enable_shadows()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        <StandardMaterial as Material>::prepass_vertex_shader()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        <StandardMaterial as Material>::prepass_fragment_shader()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        <StandardMaterial as Material>::deferred_vertex_shader()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        <StandardMaterial as Material>::deferred_fragment_shader()
    }

    fn specialize(
        pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let samples = key.mesh_key.msaa_samples();
        let data = key.bind_group_data;
        <StandardMaterial as Material>::specialize(
            pipeline,
            descriptor,
            layout,
            MaterialPipelineKey::<StandardMaterial> {
                mesh_key: key.mesh_key,
                bind_group_data: data.base,
            },
        )?;

        if data.coverage != CoverageMode::Off {
            // Write deterministic sample masks in the fragment shader instead of
            // hardware alpha-to-coverage, which can dither coverage on Vulkan.
            descriptor.multisample.alpha_to_coverage_enabled = false;
        }

        let msaa_def = match samples {
            2 => "WORLD_MSAA_2",
            4 => "WORLD_MSAA_4",
            8 => "WORLD_MSAA_8",
            _ => "WORLD_MSAA_1",
        };
        descriptor.vertex.shader_defs.push(msaa_def.into());

        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.push(msaa_def.into());

            if data.blend {
                fragment.shader_defs.push("WORLD_BLEND".into());
            }

            if let Some(compare) = data.alpha_test {
                fragment.shader_defs.push("WORLD_ALPHA_TEST".into());
                fragment.shader_defs.push(compare_def(compare).into());
            }

            if data.coverage != CoverageMode::Off {
                fragment.shader_defs.push("WORLD_COVERAGE".into());

                if data.coverage == CoverageMode::Discard {
                    fragment.shader_defs.push("WORLD_COVERAGE_DISCARD".into());
                }
            }
        }

        Ok(())
    }
}

/// Registers the world-material shader and material.
pub(crate) struct WorldMaterialPlugin;

impl Plugin for WorldMaterialPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            WORLD_MATERIAL_SHADER_HANDLE,
            "world_material.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<WorldMaterial>::default());
    }
}

/// Returns the shader define that selects one NIF alpha comparison.
fn compare_def(compare: Compare) -> &'static str {
    match compare {
        Compare::Always => "WORLD_COMPARE_ALWAYS",
        Compare::Less => "WORLD_COMPARE_LESS",
        Compare::Equal => "WORLD_COMPARE_EQUAL",
        Compare::LessEqual => "WORLD_COMPARE_LESS_EQUAL",
        Compare::Greater => "WORLD_COMPARE_GREATER",
        Compare::NotEqual => "WORLD_COMPARE_NOT_EQUAL",
        Compare::GreaterEqual => "WORLD_COMPARE_GREATER_EQUAL",
        Compare::Never => "WORLD_COMPARE_NEVER",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_material_uses_its_centroid_vertex_shader() {
        let ShaderRef::Handle(handle) = WorldMaterial::vertex_shader() else {
            panic!("world material must use its own vertex shader");
        };
        assert_eq!(handle.id(), WORLD_MATERIAL_SHADER_HANDLE.id());

        let source = include_str!("world_material.wesl");
        assert!(source.contains("struct WorldVertexOutput"));
        assert!(
            source
                .matches("@interpolate(perspective, centroid)")
                .count()
                >= 4
        );
        assert!(source.contains("@interpolate(flat) instance_index"));
    }
}
