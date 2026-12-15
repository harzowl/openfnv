//! Precipitation billboard material and its shader specialization.

use core::marker::PhantomData;

use bevy::render::render_resource::{ColorWrites, CompareFunction};
use openfnv_formats_nif::PrecipitationBillboard;

use crate::precipitation_geometry::PrecipitationGeometry;
use crate::sky_material::*;

/// The compiled precipitation vertex and fragment shader.
const PRECIPITATION_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x6F2A_9C31_4D7B_4E18_9B52_1A7C_3E64_8D05),
    PhantomData,
);

/// Pipeline permutation key: billboard basis and snow rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PrecipitationMaterialKey {
    /// Whether the billboard faces the camera instead of rotating about up.
    pub(crate) face: bool,

    /// Whether the snow rotation shader branch runs.
    pub(crate) snow: bool,
}

/// Uniform block shared by precipitation shaders and materials.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub(crate) struct PrecipitationUniform {
    /// Rotated particle velocity in system space, game axes.
    pub(crate) velocity: Vec4,

    /// Minimum wrap corner in system space, game axes.
    pub(crate) bounds_min: Vec4,

    /// Maximum wrap corner in system space, game axes.
    pub(crate) bounds_max: Vec4,

    /// Local eye position in the weather root frame.
    pub(crate) eye: Vec4,

    /// `x` is elapsed time and `z` is snow rotation speed.
    pub(crate) params: Vec4,

    /// Camera up direction in game axes.
    pub(crate) cam_up: Vec4,

    /// Pixel-shader ambient constant.
    ///
    /// The retail value is static white in the executable, but the runtime
    /// producer was not resolved; the renderer uses `(1, 1, 1, 1)`.
    pub(crate) ambient: Vec4,

    /// `x` is the active particle count.
    pub(crate) counts: Vec4,
}

/// Unlit alpha-blended precipitation material.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(PrecipitationMaterialKey)]
pub(crate) struct PrecipitationMaterial {
    /// Per-system geometry and animation constants.
    #[uniform(0)]
    uniform: PrecipitationUniform,

    /// Per-system precipitation texture, when decoded.
    #[texture(1)]
    #[sampler(2)]
    #[dependency]
    pub(crate) base_color_texture: Option<Handle<Image>>,

    /// Billboard orientation selected by the precipitation system.
    billboard: PrecipitationBillboard,

    /// Whether the model path selected the rotating snow shader.
    snow: bool,
}

impl PrecipitationMaterial {
    /// Builds a material from one system's generated geometry.
    #[must_use]
    pub(crate) fn new(
        geometry: &PrecipitationGeometry,
        texture: Option<Handle<Image>>,
        snow: bool,
    ) -> Self {
        let vec3 = |value: [f32; 3]| Vec4::new(value[0], value[1], value[2], 0.0);

        Self {
            uniform: PrecipitationUniform {
                velocity: vec3(geometry.velocity),
                bounds_min: vec3(geometry.min_position),
                bounds_max: vec3(geometry.max_position),
                eye: Vec4::new(0.0, 0.0, 0.0, 1.0),
                params: Vec4::new(0.0, 0.0, geometry.rotation_speed, 0.0),
                cam_up: Vec4::new(0.0, 0.0, 1.0, 0.0),
                ambient: Vec4::new(1.0, 1.0, 1.0, 1.0),
                counts: Vec4::new(f32::from(geometry.particle_count), 0.0, 0.0, 0.0),
            },
            base_color_texture: texture,
            billboard: geometry.billboard,
            snow,
        }
    }

    /// Sets the accumulated animation time in seconds.
    pub(crate) fn set_time(&mut self, seconds: f32) {
        self.uniform.params.x = seconds;
    }

    /// Sets the number of active particles drawn for this system.
    pub(crate) fn set_active_particles(&mut self, count: u16) {
        self.uniform.counts.x = f32::from(count);
    }

    /// Sets the camera up vector in game axes.
    pub(crate) fn set_camera_up(&mut self, up: [f32; 3]) {
        self.uniform.cam_up = Vec4::new(up[0], up[1], up[2], 0.0);
    }

    /// Returns the uniform block for material tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn uniform(&self) -> &PrecipitationUniform {
        &self.uniform
    }
}

impl From<&PrecipitationMaterial> for PrecipitationMaterialKey {
    fn from(material: &PrecipitationMaterial) -> Self {
        Self {
            face: material.billboard == PrecipitationBillboard::CameraFacing,
            snow: material.snow,
        }
    }
}

/// Selects alpha blending for precipitation.
fn precipitation_alpha(_material: &PrecipitationMaterial) -> AlphaMode {
    AlphaMode::Blend
}

/// Returns the neutral transparent sort bias for precipitation.
fn precipitation_bias(_material: &PrecipitationMaterial) -> f32 {
    0.0
}

/// Applies the precipitation shader variant and fixed pipeline state.
fn apply_precipitation_state(
    descriptor: &mut RenderPipelineDescriptor,
    data: PrecipitationMaterialKey,
) {
    let mut defs = vec![if data.face {
        "PRECIP_BILLBOARD_FACE".into()
    } else {
        "PRECIP_BILLBOARD_UP".into()
    }];

    if data.snow {
        defs.push("PRECIP_SNOW".into());
    }

    descriptor.vertex.shader_defs.extend(defs.clone());
    descriptor.primitive.cull_mode = None;
    descriptor.multisample.alpha_to_coverage_enabled = false;

    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment.shader_defs.extend(defs);

        if let Some(target) = fragment.targets.first_mut().and_then(Option::as_mut) {
            target.write_mask = precipitation_write_mask();
        }
    }

    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.depth_write_enabled = Some(false);
        depth.depth_compare = Some(precipitation_depth_compare());
        depth.bias.constant = 0;
        depth.bias.slope_scale = 0.0;
        depth.bias.clamp = 0.0;
    }
}

/// Specializes one precipitation billboard and snow shader variant.
fn precipitation_specialize(
    _pipeline: &MaterialPipeline,
    descriptor: &mut RenderPipelineDescriptor,
    _layout: &MeshVertexBufferLayoutRef,
    key: MaterialPipelineKey<PrecipitationMaterial>,
) -> Result<(), SpecializedMeshPipelineError> {
    apply_precipitation_state(descriptor, key.bind_group_data);

    Ok(())
}

sky_material_impl!(
    PrecipitationMaterial,
    PRECIPITATION_SHADER_HANDLE.into(),
    PRECIPITATION_SHADER_HANDLE,
    precipitation_alpha,
    precipitation_bias,
    precipitation_specialize
);

/// Returns the retail less-equal depth comparison in Bevy's reverse depth.
fn precipitation_depth_compare() -> CompareFunction {
    CompareFunction::GreaterEqual
}

/// Returns the retail RGB-only colour write mask.
fn precipitation_write_mask() -> ColorWrites {
    ColorWrites::RED | ColorWrites::GREEN | ColorWrites::BLUE
}

/// Registers the precipitation material and its shader.
pub(crate) struct PrecipitationMaterialPlugin;

impl Plugin for PrecipitationMaterialPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            PRECIPITATION_SHADER_HANDLE,
            "precipitation.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<PrecipitationMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use openfnv_formats_nif::{
        PrecipitationBillboard, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
        PrecipitationVolume,
    };

    use super::*;
    use crate::precipitation_geometry::build_geometry;

    fn system(billboard: PrecipitationBillboard) -> PrecipitationSystem {
        PrecipitationSystem {
            billboard,
            texture: None,
            emitter: openfnv_formats_nif::PrecipitationEmitter {
                speed: 1.0,
                speed_variation: 0.0,
                declination: 0.0,
                declination_variation: 0.0,
                planar_angle: 0.0,
                planar_angle_variation: 0.0,
                initial_radius: 2.0,
                life_span: 1.0,
                birth_rate: 4.0,
                volume: PrecipitationVolume::Box {
                    transform: PrecipitationTransform::IDENTITY,
                    width: 2.0,
                    height: 2.0,
                    depth: 2.0,
                },
            },
            rotation_speed: 0.75,
            world_space: false,
            template: PrecipitationTemplate::Quad,
        }
    }

    fn geometry(billboard: PrecipitationBillboard) -> PrecipitationGeometry {
        build_geometry(&system(billboard), 7).expect("geometry")
    }

    #[test]
    fn sets_geometry_uniforms_and_animation_controls() {
        let geometry = geometry(PrecipitationBillboard::CameraFacing);
        let mut material = PrecipitationMaterial::new(&geometry, None, true);

        assert_eq!(material.uniform().velocity, Vec4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(
            material.uniform().bounds_min,
            Vec4::new(-1.0, -1.0, 0.0, 0.0)
        );
        assert_eq!(material.uniform().bounds_max, Vec4::new(1.0, 1.0, 1.0, 0.0));
        assert_eq!(material.uniform().eye, Vec4::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(material.uniform().params, Vec4::new(0.0, 0.0, 0.75, 0.0));
        assert_eq!(material.uniform().ambient, Vec4::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(material.uniform().counts.x, 4.0);

        material.set_time(12.5);
        material.set_active_particles(2);
        material.set_camera_up([0.0, 0.5, 0.5]);

        assert_eq!(material.uniform().params.x, 12.5);
        assert_eq!(material.uniform().counts.x, 2.0);
        assert_eq!(material.uniform().cam_up, Vec4::new(0.0, 0.5, 0.5, 0.0));
    }

    #[test]
    fn selects_the_retail_blend_and_shader_variant() {
        use bevy::pbr::Material as _;

        let facing = PrecipitationMaterial::new(
            &geometry(PrecipitationBillboard::CameraFacing),
            None,
            false,
        );
        let snow =
            PrecipitationMaterial::new(&geometry(PrecipitationBillboard::CameraUp), None, true);

        assert_eq!(facing.alpha_mode(), AlphaMode::Blend);
        assert!(!PrecipitationMaterial::enable_prepass());
        assert!(!PrecipitationMaterial::enable_shadows());
        assert!(!PrecipitationMaterial::enable_oit());
        assert_eq!(
            facing.bind_group_data(),
            PrecipitationMaterialKey {
                face: true,
                snow: false,
            }
        );
        assert_eq!(
            snow.bind_group_data(),
            PrecipitationMaterialKey {
                face: false,
                snow: true,
            }
        );
        assert_eq!(precipitation_depth_compare(), CompareFunction::GreaterEqual);
        assert_eq!(
            precipitation_write_mask(),
            ColorWrites::RED | ColorWrites::GREEN | ColorWrites::BLUE
        );
    }

    #[test]
    fn applies_shader_variant_and_pipeline_state() {
        use bevy::render::render_resource::{
            ColorTargetState, DepthBiasState, DepthStencilState, FragmentState, StencilState,
            TextureFormat,
        };
        use bevy::shader::ShaderDefVal;

        let mut descriptor = RenderPipelineDescriptor {
            fragment: Some(FragmentState {
                targets: vec![Some(ColorTargetState::from(TextureFormat::Rgba8Unorm))],
                ..FragmentState::default()
            }),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: None,
                depth_compare: None,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            ..RenderPipelineDescriptor::default()
        };
        apply_precipitation_state(
            &mut descriptor,
            PrecipitationMaterialKey {
                face: false,
                snow: true,
            },
        );

        let expected = [
            ShaderDefVal::Bool("PRECIP_BILLBOARD_UP".into(), true),
            ShaderDefVal::Bool("PRECIP_SNOW".into(), true),
        ];
        assert_eq!(descriptor.vertex.shader_defs, expected);
        assert_eq!(
            &descriptor.fragment.as_ref().expect("fragment").shader_defs,
            &expected
        );
        assert_eq!(descriptor.primitive.cull_mode, None);
        assert!(!descriptor.multisample.alpha_to_coverage_enabled);

        let Some(Some(target)) = descriptor
            .fragment
            .as_ref()
            .and_then(|fragment| fragment.targets.first())
        else {
            panic!("target");
        };
        let depth = descriptor.depth_stencil.expect("depth");
        assert_eq!(
            target.write_mask,
            ColorWrites::RED | ColorWrites::GREEN | ColorWrites::BLUE
        );
        assert_eq!(depth.depth_write_enabled, Some(false));
        assert_eq!(depth.depth_compare, Some(CompareFunction::GreaterEqual));
        assert_eq!(depth.bias.constant, 0);
        assert_eq!(depth.bias.slope_scale, 0.0);
        assert_eq!(depth.bias.clamp, 0.0);
    }
}
