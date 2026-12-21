//! Atmosphere dome material that depth-tests behind opaque terrain.

pub(crate) mod cloud_scroll;
pub(crate) mod color;
pub(crate) mod exterior_fog;
pub(crate) mod fog;
pub(crate) mod frame;
pub(crate) mod interior;

use core::marker::PhantomData;

use crate::sky::dome::material::*;

/// The compiled atmosphere dome fragment shader.
const SKY_ATMOSPHERE_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x2B6C_9D41_7E53_4A18_9F20_3C8D_6E71_B4A9),
    PhantomData,
);

/// Material uniform shared by the atmosphere dome.
#[derive(Clone, Copy, Debug, ShaderType)]
pub(crate) struct SkyAtmosphereUniform {
    /// Linear tint multiplying the mesh's baked palette colour.
    pub(crate) tint: Vec4,
}

/// Unlit alpha-blended atmosphere material whose fragments write far-plane depth.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct SkyAtmosphereMaterial {
    /// Uniform carrying the linear tint.
    #[uniform(0)]
    uniform: SkyAtmosphereUniform,

    /// Transparent phase sort bias.
    bias: SkyDepthBias,
}

impl SkyAtmosphereMaterial {
    /// Builds an atmosphere material that leaves the baked colours unchanged.
    #[must_use]
    pub(crate) fn new(depth_bias: f32) -> Self {
        Self {
            uniform: SkyAtmosphereUniform {
                tint: crate::math::vec4_rgba(1.0, 1.0, 1.0, 1.0),
            },
            bias: SkyDepthBias::new(depth_bias),
        }
    }
}

/// Selects alpha blending for the atmosphere dome.
fn atmosphere_alpha(_material: &SkyAtmosphereMaterial) -> AlphaMode {
    AlphaMode::Blend
}

/// Returns the atmosphere material's transparent sort bias.
fn atmosphere_bias(material: &SkyAtmosphereMaterial) -> f32 {
    material.bias.value()
}

/// Draws both dome faces with far-plane depth testing.
fn atmosphere_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    _layout: &MeshVertexBufferLayoutRef,
    _key: MaterialPipelineKey<SkyAtmosphereMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.primitive.cull_mode = None;
    far_plane_depth(descriptor);

    Ok(())
}

sky_material_impl!(
    SkyAtmosphereMaterial,
    ShaderRef::Default,
    SKY_ATMOSPHERE_SHADER_HANDLE,
    atmosphere_alpha,
    atmosphere_bias,
    atmosphere_specialize
);

/// Registers the atmosphere material and its shader.
pub(crate) struct SkyAtmospherePlugin;

impl Plugin for SkyAtmospherePlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            SKY_ATMOSPHERE_SHADER_HANDLE,
            "atmosphere.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<SkyAtmosphereMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_sort_bias_and_alpha_blending() {
        let material = SkyAtmosphereMaterial::new(-2_000_000.0);

        assert_eq!(
            material.uniform.tint,
            crate::math::vec4_rgba(1.0, 1.0, 1.0, 1.0)
        );
        assert_eq!(material.alpha_mode(), AlphaMode::Blend);
        assert_eq!(material.depth_bias(), -2_000_000.0);
    }

    #[test]
    fn shader_writes_far_plane_depth() {
        let source = include_str!("atmosphere.wesl");

        assert!(source.contains("@builtin(frag_depth) depth: f32"));
        assert!(source.contains("output.depth = 0.0;"));
    }
}
