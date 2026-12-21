//! Precipitation billboard material and its shader specialization.

use crate::math::shader_vec4;
use core::marker::PhantomData;

use bevy::render::render_resource::{ColorWrites, CompareFunction};
use openfnv_core::Basis;
use openfnv_formats_nif::{PrecipitationBillboard, PrecipitationTransform};

use super::geometry::PrecipitationGeometry;
use crate::sky::dome::material::*;

/// The compiled precipitation vertex and fragment shader.
const PRECIPITATION_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x6F2A_9C31_4D7B_4E18_9B52_1A7C_3E64_8D05),
    PhantomData,
);

/// Pixel-shader ambient for weather-shader precipitation systems.
///
/// The retail weather shader initializes its ambient constant to white and
/// leaves it unchanged at runtime.
const WEATHER_AMBIENT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// Pixel-shader ambient for gravity-driven standard particle systems.
///
/// Standard particles output texture colour times vertex colour without an
/// added ambient term.
const STANDARD_PARTICLE_AMBIENT: [f32; 4] = [0.0; 4];

/// Pipeline permutation key: billboard basis and snow rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PrecipitationMaterialKey {
    /// Whether the billboard faces the camera instead of rotating about up.
    pub(crate) face: bool,

    /// Whether gravity-driven standard particles use the fixed screen basis.
    pub(crate) screen: bool,

    /// Whether gravity-driven standard particles use the CPU simulation path.
    pub(crate) standard: bool,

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

    /// `x` is elapsed time, `y` is particle lifetime, `z` is snow rotation
    /// speed and `w` is the current frame step in seconds.
    pub(crate) params: Vec4,

    /// Camera up direction in system space and game axes.
    ///
    /// This is the shader boundary; callers pass the camera [`Basis`].
    pub(crate) cam_up: Vec4,

    /// Camera right direction in system space and game axes.
    ///
    /// This is the shader boundary; callers pass the camera [`Basis`].
    pub(crate) cam_right: Vec4,

    /// Pixel-shader ambient constant: white for the weather shader, zero for
    /// gravity-driven standard particles.
    pub(crate) ambient: Vec4,

    /// `x` is the active particle count.
    pub(crate) counts: Vec4,

    /// Constant acceleration in system space used for falling particles.
    pub(crate) gravity: Vec4,

    /// Box emitter centre in system space; `w` is one for a box volume.
    pub(crate) spawn_origin: Vec4,

    /// Full box width vector in system space.
    pub(crate) spawn_x: Vec4,

    /// Full box height vector in system space.
    pub(crate) spawn_y: Vec4,

    /// Full box-depth spawn offset vector in system space.
    pub(crate) spawn_extent: Vec4,

    /// `x` is grow time, `y` is fade time and `z` is the minimum base scale.
    pub(crate) grow_fade: Vec4,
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

    /// Whether the system uses gravity-driven standard-particle presentation.
    gravity_driven: bool,

    /// Model-space placement of this system, used to map camera uniforms into
    /// system space.
    placement: PrecipitationTransform,
}

impl PrecipitationMaterial {
    /// Builds a material from one system's generated geometry.
    #[must_use]
    pub(crate) fn new(
        geometry: &PrecipitationGeometry,
        texture: Option<Handle<Image>>,
        snow: bool,
    ) -> Self {
        let vec3 = |x: f32, y: f32, z: f32| crate::math::vec4_xyz(x, y, z);
        let eye = geometry
            .placement
            .inverse()
            .apply_point(openfnv_core::Position::ZERO);
        let grow_fade = geometry
            .grow_fade
            .unwrap_or(openfnv_formats_nif::PrecipitationGrowFade {
                grow_time: 0.0,
                fade_time: 0.0,
                base_scale: 1.0,
            });
        let gravity = geometry.gravity;
        let gravity_driven =
            (gravity.x != 0.0 || gravity.y != 0.0 || gravity.z != 0.0) && geometry.life_span > 0.0;
        let ambient = if gravity_driven {
            STANDARD_PARTICLE_AMBIENT
        } else {
            WEATHER_AMBIENT
        };

        Self {
            uniform: PrecipitationUniform {
                velocity: vec3(
                    geometry.velocity.x,
                    geometry.velocity.y,
                    geometry.velocity.z,
                ),
                bounds_min: vec3(
                    geometry.bounds.min.x,
                    geometry.bounds.min.y,
                    geometry.bounds.min.z,
                ),
                bounds_max: vec3(
                    geometry.bounds.max.x,
                    geometry.bounds.max.y,
                    geometry.bounds.max.z,
                ),
                eye: crate::math::vec4_point(eye.x, eye.y, eye.z),
                params: Vec4::from_array([0.0, geometry.life_span, geometry.rotation_speed, 0.0]),
                cam_up: crate::math::vec4_z_axis(),
                cam_right: crate::math::vec4_x(1.0),
                ambient: Vec4::from_array(ambient),
                counts: crate::math::vec4_x(f32::from(geometry.particle_count)),
                gravity: vec3(geometry.gravity.x, geometry.gravity.y, geometry.gravity.z),
                spawn_origin: shader_vec4(
                    geometry.spawn_origin.x,
                    geometry.spawn_origin.y,
                    geometry.spawn_origin.z,
                    if geometry.spawn_box { 1.0 } else { 0.0 },
                ),
                spawn_x: vec3(geometry.spawn_x.x, geometry.spawn_x.y, geometry.spawn_x.z),
                spawn_y: vec3(geometry.spawn_y.x, geometry.spawn_y.y, geometry.spawn_y.z),
                spawn_extent: vec3(
                    geometry.spawn_extent.x,
                    geometry.spawn_extent.y,
                    geometry.spawn_extent.z,
                ),
                grow_fade: crate::math::vec4_xyz(
                    grow_fade.grow_time,
                    grow_fade.fade_time,
                    grow_fade.base_scale,
                ),
            },
            base_color_texture: texture,
            billboard: geometry.billboard,
            snow,
            gravity_driven,
            placement: geometry.placement,
        }
    }

    /// Updates the system placement and the local eye uniform after a root move.
    pub(crate) fn set_placement(&mut self, placement: PrecipitationTransform) {
        let eye = placement
            .inverse()
            .apply_point(openfnv_core::Position::ZERO);
        self.placement = placement;
        self.uniform.eye = crate::math::vec4_point(eye.x, eye.y, eye.z);
    }

    /// Sets the accumulated animation time in seconds.
    pub(crate) fn set_time(&mut self, seconds: f32) {
        self.uniform.params.x = seconds;
    }

    /// Sets the current frame step used by gravity integration in seconds.
    ///
    /// The original game timer clamps a frame delta above 166 milliseconds;
    /// this matches that upper bound.
    pub(crate) fn set_frame_seconds(&mut self, seconds: f32) {
        self.uniform.params.w = seconds.clamp(0.0, 0.166);
    }

    /// Sets the number of active particles drawn for this system.
    pub(crate) fn set_active_particles(&mut self, count: u16) {
        self.uniform.counts.x = f32::from(count);
    }

    /// Sets the camera right and up vectors from game axes into system space.
    pub(crate) fn set_camera_basis(&mut self, camera: Basis) {
        let inverse = self.placement.inverse();
        let right = inverse.apply_direction(camera.right);
        let up = inverse.apply_direction(camera.up);
        self.uniform.cam_right = crate::math::vec4_xyz(right.x, right.y, right.z);
        self.uniform.cam_up = crate::math::vec4_xyz(up.x, up.y, up.z);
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
            face: material.billboard == PrecipitationBillboard::CameraFacing
                && !material.gravity_driven,
            screen: material.gravity_driven,
            standard: material.gravity_driven,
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
    let mut defs = vec![if data.screen {
        "PRECIP_BILLBOARD_SCREEN".into()
    } else if data.face {
        "PRECIP_BILLBOARD_FACE".into()
    } else {
        "PRECIP_BILLBOARD_UP".into()
    }];

    if data.standard {
        defs.push("PRECIP_STANDARD".into());
    }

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
mod tests;
