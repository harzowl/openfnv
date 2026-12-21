//! Cloud layer material with previous/current texture crossfade.

use core::marker::PhantomData;

use crate::sky::dome::material::*;

/// The compiled cloud layer fragment shader.
const SKY_CLOUD_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x4D7A_1E62_9B3C_48F5_8A21_6C0D_5E7B_9F14),
    PhantomData,
);

/// Material uniform shared by the cloud layers.
#[derive(Clone, Copy, Debug, ShaderType)]
pub(crate) struct SkyCloudUniform {
    /// Stored-color tint in normalized RGB and alpha.
    pub(crate) tint: Vec4,

    /// `x` is the incoming texture's blend share, `y` the vertical scroll and
    /// `z` the image-space sky brightness.
    pub(crate) params: Vec4,
}

/// Unlit alpha-blended cloud layer material with a crossfade texture.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct SkyCloudMaterial {
    /// Uniform carrying the tint, crossfade share and scroll offset.
    #[uniform(0)]
    uniform: SkyCloudUniform,

    /// Current base cloud texture.
    #[texture(1)]
    #[sampler(2)]
    #[dependency]
    pub(crate) base_color_texture: Option<Handle<Image>>,

    /// Incoming weather texture blended over the base during a transition.
    #[texture(3)]
    #[sampler(4)]
    #[dependency]
    pub(crate) transition_texture: Option<Handle<Image>>,

    /// Transparent phase sort bias.
    bias: SkyDepthBias,
}

impl SkyCloudMaterial {
    /// Builds a cloud material with white tint and no transition.
    #[must_use]
    pub(crate) fn new(depth_bias: f32) -> Self {
        Self {
            uniform: SkyCloudUniform {
                tint: crate::math::vec4_rgba(1.0, 1.0, 1.0, 1.0),
                params: crate::math::vec4_z_axis(),
            },
            base_color_texture: None,
            transition_texture: None,
            bias: SkyDepthBias::new(depth_bias),
        }
    }

    /// Sets the stored-color cloud tint.
    pub(crate) fn set_tint(&mut self, color: openfnv_core::Rgb) {
        self.uniform.tint = crate::math::vec4_rgba(color.red, color.green, color.blue, 1.0);
    }

    /// Sets the transition share from zero through one.
    pub(crate) fn set_transition(&mut self, blend: f32) {
        self.uniform.params.x = blend.clamp(0.0, 1.0);
    }

    /// Sets the vertical texture scroll offset in turns.
    pub(crate) fn set_scroll(&mut self, scroll: f32) {
        self.uniform.params.y = scroll;
    }

    /// Sets the image-space sky brightness applied to the stored output.
    pub(crate) fn set_sky_brightness(&mut self, brightness: f32) {
        self.uniform.params.z = brightness;
    }
}

/// Selects alpha blending for the cloud layers.
fn cloud_alpha(_material: &SkyCloudMaterial) -> AlphaMode {
    AlphaMode::Blend
}

/// Returns the cloud material's transparent sort bias.
fn cloud_bias(material: &SkyCloudMaterial) -> f32 {
    material.bias.value()
}

/// Draws both cloud faces so the dome is visible from inside.
fn cloud_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    _layout: &MeshVertexBufferLayoutRef,
    _key: MaterialPipelineKey<SkyCloudMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.primitive.cull_mode = None;
    far_plane_depth(descriptor);

    Ok(())
}

sky_material_impl!(
    SkyCloudMaterial,
    ShaderRef::Default,
    SKY_CLOUD_SHADER_HANDLE,
    cloud_alpha,
    cloud_bias,
    cloud_specialize
);

/// Registers the cloud material and its shader.
pub(crate) struct SkyCloudPlugin;

impl Plugin for SkyCloudPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            SKY_CLOUD_SHADER_HANDLE,
            "cloud.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<SkyCloudMaterial>::default());
    }
}

#[cfg(test)]
mod tests;
