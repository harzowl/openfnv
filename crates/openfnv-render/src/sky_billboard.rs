//! Sky billboard material for the sun and moon quads.

use core::marker::PhantomData;

use crate::sky_material::*;
use bevy::render::render_resource::CompareFunction;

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

    /// Input-linear additive blending.
    Additive,

    /// Display-space additive blending matching the retail sky renderer.
    DisplayAdditive,

    /// Retail HDR additive blending scaled by the sky brightness setting.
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
    depth_bias: f32,
}

impl SkyBillboardMaterial {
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
                mode: Vec4::new(
                    f32::from(u8::from(additive)),
                    f32::from(u8::from(display_space)),
                    f32::from(u8::from(hdr)),
                    1.0,
                ),
            },
            base_color_texture: texture,
            blend,
            depth_bias,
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

    Vec4::new(linear.red, linear.green, linear.blue, linear.alpha)
}

/// Selects the pipeline blend mode for one sky billboard.
fn billboard_alpha(material: &SkyBillboardMaterial) -> AlphaMode {
    match material.blend {
        SkyBlendMode::Alpha => AlphaMode::Blend,
        SkyBlendMode::Additive | SkyBlendMode::DisplayAdditive | SkyBlendMode::HdrAdditive => {
            AlphaMode::Add
        }
    }
}

/// Returns the billboard's transparent sort bias.
fn billboard_bias(material: &SkyBillboardMaterial) -> f32 {
    material.depth_bias
}

/// Draws both billboard faces with far-plane depth testing.
fn billboard_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    _layout: &MeshVertexBufferLayoutRef,
    _key: MaterialPipelineKey<SkyBillboardMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    descriptor.primitive.cull_mode = None;

    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.depth_compare = Some(CompareFunction::GreaterEqual);
        depth.bias.constant = 0;
        depth.bias.slope_scale = 0.0;
        depth.bias.clamp = 0.0;
    }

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
            "sky_billboard.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<SkyBillboardMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_sort_bias_and_selects_the_blend_mode() {
        let base = SkyBillboardMaterial::new(
            Color::srgb(0.5, 0.5, 0.5),
            None,
            SkyBlendMode::Alpha,
            -1_500_000.0,
        );
        let glare = SkyBillboardMaterial::new(
            Color::srgb(0.5, 0.5, 0.5),
            None,
            SkyBlendMode::Additive,
            -500_000.0,
        );
        let moon = SkyBillboardMaterial::new(
            Color::srgb(0.5, 0.5, 0.5),
            None,
            SkyBlendMode::DisplayAdditive,
            -1_300_000.0,
        );
        let hdr = SkyBillboardMaterial::new(
            Color::srgb(0.5, 0.5, 0.5),
            None,
            SkyBlendMode::HdrAdditive,
            -1_200_000.0,
        );

        assert_eq!(base.alpha_mode(), AlphaMode::Blend);
        assert_eq!(base.depth_bias(), -1_500_000.0);
        assert_eq!(base.uniform.mode.x, 0.0);
        assert_eq!(base.uniform.mode.y, 0.0);
        assert!((base.uniform.base_color.x - 0.214_041_14).abs() < 1e-6);
        assert_eq!(glare.alpha_mode(), AlphaMode::Add);
        assert_eq!(glare.depth_bias(), -500_000.0);
        assert_eq!(glare.uniform.mode.x, 1.0);
        assert_eq!(glare.uniform.mode.y, 0.0);
        assert_eq!(moon.alpha_mode(), AlphaMode::Add);
        assert_eq!(moon.uniform.mode.x, 1.0);
        assert_eq!(moon.uniform.mode.y, 1.0);
        assert_eq!(hdr.alpha_mode(), AlphaMode::Add);
        assert_eq!(hdr.uniform.mode.x, 1.0);
        assert_eq!(hdr.uniform.mode.z, 1.0);
        assert!((hdr.uniform.mode.w - 1.0).abs() < 1e-6);
        assert!((moon.uniform.mode.w - 1.0).abs() < 1e-6);
        assert!((base.uniform.mode.w - 1.0).abs() < 1e-6);
    }

    #[test]
    fn applies_the_resolved_sky_brightness() {
        let mut material = SkyBillboardMaterial::new(
            Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
            None,
            SkyBlendMode::HdrAdditive,
            -1_200_000.0,
        );

        material.set_sky_brightness(0.88);

        assert!((material.uniform.mode.w - 0.88).abs() < 1e-6);
    }

    #[test]
    fn updates_the_linear_tint() {
        let mut material = SkyBillboardMaterial::new(
            Color::linear_rgba(0.0, 0.0, 0.0, 0.0),
            None,
            SkyBlendMode::Alpha,
            0.0,
        );

        material.set_base_color(Color::srgba(1.0, 0.5, 0.0, 0.25));

        assert!((material.uniform.base_color.x - 1.0).abs() < 1e-6);
        assert!((material.uniform.base_color.y - 0.214_041_14).abs() < 1e-6);
        assert!(material.uniform.base_color.z.abs() < 1e-6);
        assert!((material.uniform.base_color.w - 0.25).abs() < 1e-6);
    }
}
