//! Sky billboard material for the sun and moon quads.

use core::marker::PhantomData;

use crate::sky::dome::material::*;

/// The compiled sky billboard fragment shader.
const SKY_BILLBOARD_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x9C2B_4F17_6D8A_43E1_A52C_7E90_1B4D_6F38),
    PhantomData,
);

/// How a sky billboard combines with the rendered sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SkyBlendMode {
    /// Straight source-alpha blending.
    Alpha,

    /// Stored display-space additive blending matching the retail sky renderer.
    DisplayAdditive,

    /// HDR additive blending scaled by the sky brightness setting.
    HdrAdditive,
}

/// Material uniform shared by the sky billboard quads.
#[derive(Clone, Copy, Debug, ShaderType)]
pub(crate) struct SkyBillboardUniform {
    /// Linear display-space tint and alpha.
    pub(crate) base_color: Vec4,

    /// `x` marks additive pipelines, `y` marks display-space blending, `z`
    /// marks HDR additive blending and `w` is the image-space sky brightness.
    pub(crate) mode: Vec4,
}

/// Unlit textured sky billboard material whose fragments write far-plane depth.
///
/// The material keeps the transparent sort bias for sky layer order while
/// clamping fragments behind opaque world geometry even when a screen-aligned
/// quad plane passes near the eye.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct SkyBillboardMaterial {
    /// Uniform carrying the blended tint and blend mode flags.
    #[uniform(0)]
    uniform: SkyBillboardUniform,

    /// Sky texture, when decoded.
    #[texture(1)]
    #[sampler(2)]
    #[dependency]
    pub(crate) base_color_texture: Option<Handle<Image>>,

    /// Blending mode for this quad.
    blend: SkyBlendMode,

    /// Transparent phase sort bias.
    bias: SkyDepthBias,
}

impl SkyBillboardMaterial {
    /// Builds a sky billboard material without an initial texture.
    #[must_use]
    pub(crate) fn without_texture(base_color: Color, blend: SkyBlendMode, depth_bias: f32) -> Self {
        Self::new(base_color, None, blend, depth_bias)
    }

    /// Builds a sky billboard material with an initial tint and sort bias.
    #[must_use]
    pub(crate) fn new(
        base_color: Color,
        texture: Option<Handle<Image>>,
        blend: SkyBlendMode,
        depth_bias: f32,
    ) -> Self {
        let additive = blend != SkyBlendMode::Alpha;
        let display_space = blend == SkyBlendMode::DisplayAdditive;
        let hdr = blend == SkyBlendMode::HdrAdditive;

        Self {
            uniform: SkyBillboardUniform {
                base_color: linear_vec4(base_color),
                mode: Vec4::from_array([
                    f32::from(u8::from(additive)),
                    f32::from(u8::from(display_space)),
                    f32::from(u8::from(hdr)),
                    1.0,
                ]),
            },
            base_color_texture: texture,
            blend,
            bias: SkyDepthBias::new(depth_bias),
        }
    }

    /// Sets the linear display-space tint and alpha.
    pub(crate) fn set_base_color(&mut self, color: Color) {
        self.uniform.base_color = linear_vec4(color);
    }

    /// Sets the image-space sky brightness multiplying the stored output.
    pub(crate) fn set_sky_brightness(&mut self, brightness: f32) {
        self.uniform.mode.w = brightness;
    }
}

/// Converts a Bevy colour into linear RGBA components.
fn linear_vec4(color: Color) -> Vec4 {
    let linear = color.to_linear();

    crate::math::vec4_rgba(linear.red, linear.green, linear.blue, linear.alpha)
}

/// Selects the pipeline blend mode for one sky billboard.
fn billboard_alpha(material: &SkyBillboardMaterial) -> AlphaMode {
    match material.blend {
        SkyBlendMode::Alpha => AlphaMode::Blend,
        SkyBlendMode::DisplayAdditive | SkyBlendMode::HdrAdditive => AlphaMode::Add,
    }
}

/// Returns the billboard's transparent sort bias.
fn billboard_bias(material: &SkyBillboardMaterial) -> f32 {
    material.bias.value()
}

/// Draws both billboard faces with far-plane depth testing.
fn billboard_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    _layout: &MeshVertexBufferLayoutRef,
    _key: MaterialPipelineKey<SkyBillboardMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.primitive.cull_mode = None;

    far_plane_depth(descriptor);

    Ok(())
}

sky_material_impl!(
    SkyBillboardMaterial,
    ShaderRef::Default,
    SKY_BILLBOARD_SHADER_HANDLE,
    billboard_alpha,
    billboard_bias,
    billboard_specialize
);

/// Registers the sky billboard material and its shader.
pub(crate) struct SkyBillboardPlugin;

impl Plugin for SkyBillboardPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            SKY_BILLBOARD_SHADER_HANDLE,
            "billboard.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<SkyBillboardMaterial>::default());
    }
}

#[cfg(test)]
mod tests;
