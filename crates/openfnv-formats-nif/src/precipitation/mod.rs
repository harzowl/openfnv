//! Weather precipitation particle systems parsed from NIF models.
//!
//! Only the pieces used to build and animate precipitation geometry are kept:
//! the first emitter controller and its emitter, the first rotation modifier's
//! speed, the first planar gravity and grow/fade modifiers, a mesh-particle
//! template where present, node transforms and the resolved texture path.

mod parse;
mod transform;

pub use transform::PrecipitationTransform;

use crate::prelude::*;

/// Path compared case-insensitively to select the snow shader variants.
const SNOW_MODEL_PATH: &str = "Sky\\Snow.NIF";

/// Returns whether a precipitation model path selects the snow variants.
///
/// The retail loader compares the requested model path with `Sky\Snow.NIF`
/// ignoring ASCII case; weather flags and mesh names do not select snow.
#[must_use]
pub fn is_snow_model(path: &str) -> bool {
    path.eq_ignore_ascii_case(SNOW_MODEL_PATH)
}

/// Particle geometry information available for one precipitation system.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrecipitationModel {
    /// Renderable particle systems in model child order.
    pub systems: Vec<PrecipitationSystem>,
}

/// Billboard orientation selected for one precipitation system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecipitationBillboard {
    /// Rotate about the world up axis; the default with no billboard parent.
    CameraUp,

    /// Face the camera directly; selected by a billboard parent in mode zero.
    CameraFacing,
}

/// Runtime motion options for one precipitation system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemDynamics {
    /// First rotation modifier's angular speed in radians per second.
    pub rotation_speed: f32,

    /// Whether the particle system resets its world transform while running.
    pub world_space: bool,
}

/// One particle system's resolved precipitation parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecipitationSystem {
    /// Billboard basis selected by the system's exact parent.
    pub billboard: PrecipitationBillboard,

    /// Diffuse texture path resolved from the model properties.
    pub texture: Option<String>,

    /// Emitter parameters and volume used to build particle positions.
    pub emitter: PrecipitationEmitter,

    /// Runtime rotation speed and world-space reset behavior.
    pub dynamics: SystemDynamics,

    /// Constant planar gravity acceleration in system space, or zero.
    ///
    /// The value includes the engine's gravity strength scale and uses game
    /// units per second squared.
    pub gravity: Acceleration,

    /// First grow/fade modifier when the system has one.
    pub grow_fade: Option<PrecipitationGrowFade>,

    /// Particle-system node's model-space placement transform.
    pub placement: PrecipitationTransform,

    /// Mesh repeated for every particle, or a generated quad.
    pub template: PrecipitationTemplate,
}

/// Particle size growth and fade over a lifetime.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecipitationGrowFade {
    /// Time spent growing to full size from `base_scale`.
    pub grow_time: f32,

    /// Time spent fading from full size to `base_scale` before death.
    pub fade_time: f32,

    /// Minimum scale at the start of growth or end of fade.
    pub base_scale: f32,
}

/// Shared scalar emitter parameters decoded from emitter modifiers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmitterParameters {
    /// Base particle speed in model units per second.
    pub speed: f32,

    /// Symmetric speed variation around `speed`.
    pub speed_variation: f32,

    /// Base declination from the +Z axis in radians.
    pub declination: f32,

    /// Symmetric declination variation.
    pub declination_variation: f32,

    /// Base planar angle about +Z in radians.
    pub planar_angle: f32,

    /// Symmetric planar-angle variation.
    pub planar_angle_variation: f32,

    /// Particle radius serialized on the emitter, also the billboard quad scale.
    pub initial_radius: f32,

    /// Symmetric variation added to the emitted particle radius.
    pub initial_radius_variation: f32,

    /// Particle lifetime in seconds.
    pub life_span: f32,

    /// Symmetric variation added to the emitted particle lifetime.
    pub life_span_variation: f32,
}

impl EmitterParameters {
    /// Returns the uncapped particle count from one birth rate.
    ///
    /// The value is `birth_rate * life_span`, truncated to sixteen bits as
    /// the retail geometry builder does before applying the template cap.
    #[must_use]
    pub fn particle_count(&self, birth_rate: f32) -> u16 {
        trunc_u16(birth_rate * self.life_span)
    }
}

/// Birth rate emitted by one precipitation emitter.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EmitterEmission {
    /// Birth rate at time zero, in particles per second.
    pub birth_rate: f32,
}

impl EmitterEmission {
    /// Builds emission timing from its birth rate.
    #[must_use]
    pub const fn new(birth_rate: f32) -> Self {
        Self { birth_rate }
    }

    /// Returns the uncapped particle count at time zero for these parameters.
    #[must_use]
    pub fn particle_count(&self, parameters: &EmitterParameters) -> u16 {
        parameters.particle_count(self.birth_rate)
    }
}

/// Emitter values sampled when building precipitation geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecipitationEmitter {
    /// Shared speed, size and lifetime parameters.
    pub parameters: EmitterParameters,

    /// Birth rate at time zero, in particles per second.
    pub emission: EmitterEmission,

    /// Emitter volume and the emitter-to-system transform.
    pub volume: PrecipitationVolume,
}

impl PrecipitationEmitter {
    /// Returns the uncapped particle count at time zero.
    ///
    /// The value is `birth_rate * life_span`, truncated to sixteen bits as
    /// the retail geometry builder does before applying the template cap.
    #[must_use]
    pub fn particle_count(&self) -> u16 {
        self.emission.particle_count(&self.parameters)
    }
}

/// Axis-aligned box dimensions for a box emitter volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxDimensions {
    /// Box size along X.
    pub width: f32,

    /// Box size along Y.
    pub height: f32,

    /// Box size along Z from the NIF; seeds use the center plane.
    pub depth: f32,
}

/// Cylindrical dimensions for a cylinder emitter volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CylinderDimensions {
    /// Cylinder radius.
    pub radius: f32,

    /// Cylinder height along Z.
    pub height: f32,
}

/// Surface sampling mode serialized on a mesh emitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshEmission {
    /// Raw surface sampling mode word.
    emission_type: u32,
}

impl MeshEmission {
    /// Builds a mesh emission mode from its stored word.
    #[must_use]
    pub const fn new(emission_type: u32) -> Self {
        Self { emission_type }
    }

    /// Returns the stored surface sampling mode word.
    #[must_use]
    pub const fn emission_type(self) -> u32 {
        self.emission_type
    }
}

/// Emitter volume shape with its transform into particle-system space.
#[derive(Debug, Clone, PartialEq)]
pub enum PrecipitationVolume {
    /// Axis-aligned box centered on the emitter, with depth unused by seeds.
    Box {
        /// Emitter-to-system transform.
        transform: PrecipitationTransform,

        /// Box dimensions.
        size: BoxDimensions,
    },

    /// Spherical volume centered on the emitter.
    Sphere {
        /// Emitter-to-system transform.
        transform: PrecipitationTransform,

        /// Sphere radius.
        radius: Radius,
    },

    /// Cylindrical volume centered on the emitter along Z.
    Cylinder {
        /// Emitter-to-system transform.
        transform: PrecipitationTransform,

        /// Cylinder dimensions.
        dimensions: CylinderDimensions,
    },

    /// Mesh-emitter volume; particles sample the first emitter mesh.
    Mesh {
        /// First mesh's transform into system space.
        transform: PrecipitationTransform,

        /// First mesh geometry and its model bound.
        mesh: PrecipitationMesh,

        /// Surface sampling mode serialized on the mesh emitter.
        emission: MeshEmission,
    },
}

/// Template geometry for one particle system.
#[derive(Debug, Clone, PartialEq)]
pub enum PrecipitationTemplate {
    /// Four-corner billboard quad generated at runtime.
    Quad,

    /// Mesh-particle geometry copied for every particle.
    Mesh {
        /// Source geometry repeated for the particle count.
        geometry: PrecipitationMesh,
    },
}

/// Geometry sampled from a mesh emitter or repeated by a mesh particle system.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrecipitationMesh {
    /// Vertex positions in mesh space.
    pub positions: Vec<Position>,

    /// Texture coordinates corresponding to the vertex positions.
    pub uvs: Vec<TextureCoordinate>,

    /// Flat triangle indices into `positions`.
    pub indices: Vec<u32>,

    /// Bound sphere stored in the geometry data.
    pub bounds: BoundingSphere,
}

impl Nif {
    /// Parses precipitation particle systems reachable from the model roots.
    pub fn parse_precipitation_model(&self) -> Result<PrecipitationModel> {
        PrecipitationModel::parse(self)
    }
}

/// Truncates a float to a sixteen-bit unsigned count.
pub(crate) fn trunc_u16(value: f32) -> u16 {
    value.trunc().clamp(0.0, f32::from(u16::MAX)) as u16
}
