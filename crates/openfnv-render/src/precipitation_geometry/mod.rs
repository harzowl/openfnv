//! CPU-side geometry generation for precipitation particle systems.
//!
//! Geometry is built once when a weather precipitation model loads, matching
//! the retail builder's fixed particle count, template repetition, emitter
//! sampling and system-space wrap bounds. The vertex shader animates the
//! seeds over time.

mod sample;
mod template;

use openfnv_formats_nif::{PrecipitationBillboard, PrecipitationEmitter, PrecipitationSystem};

use sample::{Random, sampled_particles, volume_bounds, volume_velocity};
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

    Some(PrecipitationGeometry {
        billboard: system.billboard,
        rotation_speed: system.rotation_speed,
        velocity,
        min_position: bounds.min,
        max_position: bounds.max,
        particle_count: count,
        vertices,
        indices,
    })
}

/// Builds geometry with the fixed model-load seed.
pub(crate) fn build_model_geometry(
    system: &PrecipitationSystem,
    index: usize,
) -> Option<PrecipitationGeometry> {
    build_geometry(system, GEOMETRY_SEED.wrapping_add(index as u32))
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
