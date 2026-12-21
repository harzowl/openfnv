//! CPU-side geometry generation for precipitation particle systems.
//!
//! Geometry is built once when a weather precipitation model loads, matching
//! the retail builder's fixed particle count, template repetition, emitter
//! sampling and system-space wrap bounds. The vertex shader animates the
//! seeds over time.

mod sample;
mod template;

pub(crate) use sample::{Random, SinCos};

use openfnv_core::{Acceleration, Direction, Offset, Position, TextureCoordinate, Velocity};
use openfnv_formats_nif::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade, PrecipitationSystem,
    PrecipitationTransform, PrecipitationVolume,
};

use sample::EmitterMotion;
use template::Template;

/// Minimum and maximum wrap corners in system space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bounds {
    /// Minimum corner in system space.
    pub(crate) min: Position,

    /// Maximum corner in system space.
    pub(crate) max: Position,
}

impl Bounds {
    /// Extends the z range through the velocity sweep over one lifetime.
    pub(crate) fn extend_z(&mut self, velocity_z: f32, life_span: f32, translation_z: f32) {
        let end = translation_z + velocity_z * life_span;
        self.min.z = translation_z.min(end);
        self.max.z = translation_z.max(end);
    }
}

/// One vertex passed to the precipitation shader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PrecipitationVertex {
    /// Template corner position or source mesh vertex in game units.
    pub(crate) position: Position,

    /// Per-particle wrapped starting position in system space.
    pub(crate) seed: Position,

    /// Texture coordinate from the template.
    pub(crate) uv: TextureCoordinate,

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
    pub(crate) velocity: Velocity,

    /// Constant gravity acceleration in system space, or zero.
    pub(crate) gravity: Acceleration,

    /// Whether the emitter is a box whose particles are resampled each cycle.
    pub(crate) spawn_box: bool,

    /// Box emitter centre in system space.
    pub(crate) spawn_origin: Position,

    /// Full box width vector in system space.
    pub(crate) spawn_x: Offset,

    /// Full box height vector in system space.
    pub(crate) spawn_y: Offset,

    /// Full box-depth offset vector in system space, or zero.
    pub(crate) spawn_extent: Offset,

    /// Particle lifetime in seconds for gravity-driven motion.
    pub(crate) life_span: f32,

    /// Optional size growth and fade over the particle lifetime.
    pub(crate) grow_fade: Option<PrecipitationGrowFade>,

    /// Model-space placement of the particle-system node.
    pub(crate) placement: PrecipitationTransform,

    /// Wrap bounds in system space.
    pub(crate) bounds: Bounds,

    /// Capped particle count generated for the template.
    pub(crate) particle_count: u16,

    /// Generated vertices in particle order.
    pub(crate) vertices: Vec<PrecipitationVertex>,

    /// Flat triangle indices into `vertices`.
    pub(crate) indices: Vec<u32>,
}

/// Builds generated geometry for one parsed precipitation system with a
/// caller-chosen independent random seed.
#[cfg(test)]
pub(crate) fn build_geometry(
    system: &PrecipitationSystem,
    seed: u32,
) -> Option<PrecipitationGeometry> {
    let mut random = Random::new(seed);

    PrecipitationGeometry::from_random(system, &mut random)
}

impl PrecipitationGeometry {
    /// Builds generated geometry consuming draws from the shared random stream.
    pub(crate) fn from_random(system: &PrecipitationSystem, random: &mut Random) -> Option<Self> {
        let template = Template::from_template(&system.template, system.emitter.initial_radius)?;
        let count = system.emitter.particle_count().min(template.count_cap);

        if count == 0 {
            return None;
        }

        let emitter_velocity = initial_velocity(&system.emitter, random);
        let movement = EmitterMotion::from_volume(&system.emitter.volume, emitter_velocity);
        let velocity = movement.velocity;
        let transform = movement.transform;
        let mut bounds = Bounds::from_volume(&system.emitter.volume, &transform);
        bounds.extend_z(
            velocity.z,
            system.emitter.life_span,
            transform.translation.z,
        );

        let vertices = PrecipitationVertex::sample_all(
            random,
            &template,
            &system.emitter,
            &transform,
            velocity,
            count,
        )?;
        let indices = template.repeated_indices(count);
        let spawn = box_spawn(&system.emitter.volume);

        Some(Self {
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
            bounds,
            particle_count: count,
            vertices,
            indices,
        })
    }
}

/// Box emitter sampling vectors in system space.
struct BoxSpawn {
    /// Whether the volume is a box.
    is_box: bool,

    /// Box centre in system space.
    origin: Position,

    /// Full width vector in system space.
    x: Offset,

    /// Full height vector in system space.
    y: Offset,

    /// Full depth vector in system space.
    z: Offset,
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
            origin: Position::ZERO,
            x: Offset::ZERO,
            y: Offset::ZERO,
            z: Offset::ZERO,
        };
    };
    let scale = transform.scale;

    let x = transform.apply_direction(Direction::from_xy(width * scale, 0.0));
    let y = transform.apply_direction(Direction::from_xy(0.0, height * scale));
    let z = transform.apply_direction(Direction::from_xz(0.0, depth * scale));

    BoxSpawn {
        is_box: true,
        origin: transform.apply_point(Position::ZERO),
        x: Offset::new(x.x, x.y, x.z),
        y: Offset::new(y.x, y.y, y.z),
        z: Offset::new(z.x, z.y, z.z),
    }
}

/// Samples the initial particle velocity from the emitter's angle parameters.
fn initial_velocity(emitter: &PrecipitationEmitter, random: &mut Random) -> Velocity {
    let speed = emitter.speed + emitter.speed_variation * (random.unit() - 0.5);
    let declination = emitter.declination + emitter.declination_variation * random.symmetric();
    let planar = emitter.planar_angle + emitter.planar_angle_variation * random.symmetric();
    let planar_angle = SinCos::from_angle(planar);
    let declination_angle = SinCos::from_angle(declination);

    Velocity::new(
        declination_angle.sin * planar_angle.cos * speed,
        declination_angle.sin * planar_angle.sin * speed,
        declination_angle.cos * speed,
    )
}
