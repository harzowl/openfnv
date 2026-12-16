//! CPU-side geometry generation for precipitation particle systems.
//!
//! Geometry is built once when a weather precipitation model loads, matching
//! the retail builder's fixed particle count, template repetition, emitter
//! sampling and system-space wrap bounds. The vertex shader animates the
//! seeds over time.

mod sample;
mod template;

pub(crate) use sample::{Random, table_sin_cos};

use openfnv_formats_nif::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade, PrecipitationSystem,
    PrecipitationTransform, PrecipitationVolume,
};

use sample::{sampled_particles, volume_bounds, volume_velocity};
use template::{build_template, repeat_indices};

/// Fixed random-stream seed for deterministic model geometry.
const GEOMETRY_SEED: u32 = 0x1234_5678;

/// One vertex passed to the precipitation shader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PrecipitationVertex {
    /// Template corner position or source mesh vertex in game units.
    pub(crate) position: [f32; 3],

    /// Per-particle wrapped starting position in system space.
    pub(crate) seed: [f32; 3],

    /// Texture coordinate from the template.
    pub(crate) uv: [f32; 2],

    /// Particle index used to apply the active particle count.
    pub(crate) particle: u16,

    /// Lifetime phase in the range zero to one for gravity-driven motion.
    pub(crate) phase: f32,
}

/// Generated particle geometry and shader constants for one system.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PrecipitationGeometry {
    /// Billboard orientation selected by the model.
    pub(crate) billboard: PrecipitationBillboard,

    /// Snow rotation speed in radians per second.
    pub(crate) rotation_speed: f32,

    /// Velocity in system space used by wrapping and snow rotation.
    pub(crate) velocity: [f32; 3],

    /// Constant gravity acceleration in system space, or zero.
    pub(crate) gravity: [f32; 3],

    /// Whether the emitter is a box whose particles are resampled each cycle.
    pub(crate) spawn_box: bool,

    /// Box emitter centre in system space.
    pub(crate) spawn_origin: [f32; 3],

    /// Full box width vector in system space.
    pub(crate) spawn_x: [f32; 3],

    /// Full box height vector in system space.
    pub(crate) spawn_y: [f32; 3],

    /// Full box-depth offset vector in system space, or zero.
    pub(crate) spawn_extent: [f32; 3],

    /// Particle lifetime in seconds for gravity-driven motion.
    pub(crate) life_span: f32,

    /// Optional size growth and fade over the particle lifetime.
    pub(crate) grow_fade: Option<PrecipitationGrowFade>,

    /// Model-space placement of the particle-system node.
    pub(crate) placement: PrecipitationTransform,

    /// Minimum wrap bounds in system space.
    pub(crate) min_position: [f32; 3],

    /// Maximum wrap bounds in system space.
    pub(crate) max_position: [f32; 3],

    /// Capped particle count generated for the template.
    pub(crate) particle_count: u16,

    /// Generated vertices in particle order.
    pub(crate) vertices: Vec<PrecipitationVertex>,

    /// Flat triangle indices into `vertices`.
    pub(crate) indices: Vec<u32>,
}

/// Builds generated geometry for one parsed precipitation system with a
/// caller-chosen random seed.
pub(crate) fn build_geometry(
    system: &PrecipitationSystem,
    seed: u32,
) -> Option<PrecipitationGeometry> {
    let template = build_template(&system.template, system.emitter.initial_radius)?;
    let count = system.emitter.particle_count().min(template.count_cap);

    if count == 0 {
        return None;
    }

    let mut random = Random::new(seed);
    let emitter_velocity = initial_velocity(&system.emitter, &mut random);
    let (velocity, transform) = volume_velocity(&system.emitter.volume, emitter_velocity);
    let mut bounds = volume_bounds(&system.emitter.volume, &transform);
    bounds.extend_z(
        velocity[2],
        system.emitter.life_span,
        transform.translation[2],
    );

    let vertices = sampled_particles(
        &mut random,
        &template,
        &system.emitter,
        &transform,
        velocity,
        count,
    )?;
    let indices = repeat_indices(&template, count);
    let spawn = box_spawn(&system.emitter.volume);

    Some(PrecipitationGeometry {
        billboard: system.billboard,
        rotation_speed: system.rotation_speed,
        velocity,
        gravity: system.gravity,
        spawn_box: spawn.is_box,
        spawn_origin: spawn.origin,
        spawn_x: spawn.x,
        spawn_y: spawn.y,
        spawn_extent: spawn.z,
        life_span: system.emitter.life_span,
        grow_fade: system.grow_fade,
        placement: system.placement,
        min_position: bounds.min,
        max_position: bounds.max,
        particle_count: count,
        vertices,
        indices,
    })
}

/// Box emitter sampling vectors in system space.
struct BoxSpawn {
    /// Whether the volume is a box.
    is_box: bool,

    /// Box centre in system space.
    origin: [f32; 3],

    /// Full width vector in system space.
    x: [f32; 3],

    /// Full height vector in system space.
    y: [f32; 3],

    /// Full depth vector in system space.
    z: [f32; 3],
}

/// Returns the box spawn basis in system space, or zero for other volumes.
fn box_spawn(volume: &PrecipitationVolume) -> BoxSpawn {
    let PrecipitationVolume::Box {
        transform,
        width,
        height,
        depth,
    } = volume
    else {
        return BoxSpawn {
            is_box: false,
            origin: [0.0; 3],
            x: [0.0; 3],
            y: [0.0; 3],
            z: [0.0; 3],
        };
    };
    let scale = transform.scale;

    BoxSpawn {
        is_box: true,
        origin: transform.apply_point([0.0; 3]),
        x: transform.apply_rotation([width * scale, 0.0, 0.0]),
        y: transform.apply_rotation([0.0, height * scale, 0.0]),
        z: transform.apply_rotation([0.0, 0.0, depth * scale]),
    }
}

/// Returns the fixed model-load random seed for one model system.
pub(crate) fn model_seed(index: usize) -> u32 {
    GEOMETRY_SEED.wrapping_add(index as u32)
}

/// Builds geometry with the fixed model-load seed.
pub(crate) fn build_model_geometry(
    system: &PrecipitationSystem,
    index: usize,
) -> Option<PrecipitationGeometry> {
    build_geometry(system, model_seed(index))
}

/// Samples the initial particle velocity from the emitter's angle parameters.
fn initial_velocity(emitter: &PrecipitationEmitter, random: &mut Random) -> [f32; 3] {
    let speed = emitter.speed + emitter.speed_variation * (random.unit() - 0.5);
    let declination = emitter.declination + emitter.declination_variation * random.symmetric();
    let planar = emitter.planar_angle + emitter.planar_angle_variation * random.symmetric();
    let (sin_planar, cos_planar) = sample::table_sin_cos(planar);
    let (sin_declination, cos_declination) = sample::table_sin_cos(declination);

    [
        sin_declination * cos_planar * speed,
        sin_declination * sin_planar * speed,
        cos_declination * speed,
    ]
}
