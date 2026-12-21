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

/// Particle index and lifetime phase assigned to one generated vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ParticleSeed {
    /// Particle index used to apply the active particle count.
    particle: u16,

    /// Lifetime phase in the range zero to one for gravity-driven motion.
    phase: f32,
}

impl ParticleSeed {
    /// Builds the per-particle vertex seed attributes.
    #[must_use]
    pub(crate) const fn new(particle: u16, phase: f32) -> Self {
        Self { particle, phase }
    }

    /// Returns the generated vertex's template particle index.
    #[must_use]
    pub(crate) const fn particle(self) -> u16 {
        self.particle
    }

    /// Returns the lifetime phase in the zero-to-one range.
    #[must_use]
    pub(crate) const fn phase(self) -> f32 {
        self.phase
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

    /// Particle index and lifetime phase seed attributes.
    pub(crate) particle_seed: ParticleSeed,
}

/// Capped number of particles generated for one precipitation template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ParticleCount {
    /// Active particle count.
    count: u16,
}

impl ParticleCount {
    /// Builds a particle count from its capped value.
    #[must_use]
    pub(crate) const fn new(count: u16) -> Self {
        Self { count }
    }

    /// Returns the particle count as a sixteen-bit value.
    #[must_use]
    pub(crate) const fn value(self) -> u16 {
        self.count
    }

    /// Returns the particle count converted to `usize`.
    #[must_use]
    pub(crate) fn usize(self) -> usize {
        usize::from(self.count)
    }
}

/// Whether an emitter volume is a box or another analytic shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EmitterShape {
    /// Whether the volume is a box.
    is_box: bool,
}

impl EmitterShape {
    /// Builds an emitter-shape flag.
    #[must_use]
    pub(crate) const fn new(is_box: bool) -> Self {
        Self { is_box }
    }

    /// Returns whether the emitter volume is a box.
    #[must_use]
    pub(crate) const fn is_box(self) -> bool {
        self.is_box
    }
}

/// Snow rotation speed and particle lifetime for one system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PrecipitationTiming {
    /// Snow rotation speed in radians per second.
    pub(crate) rotation_speed: f32,

    /// Particle lifetime in seconds for gravity-driven motion.
    pub(crate) life_span: f32,
}

/// Velocity, gravity and timing for one precipitation system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PrecipitationMotion {
    /// Velocity in system space used by wrapping and snow rotation.
    pub(crate) velocity: Velocity,

    /// Constant gravity acceleration in system space, or zero.
    pub(crate) gravity: Acceleration,

    /// Snow rotation speed and particle lifetime.
    pub(crate) timing: PrecipitationTiming,
}

impl PrecipitationMotion {
    /// Returns whether gravity-driven motion is active for this system.
    #[must_use]
    pub(crate) fn gravity_driven(self) -> bool {
        let gravity = self.gravity;

        (gravity.x != 0.0 || gravity.y != 0.0 || gravity.z != 0.0) && self.timing.life_span > 0.0
    }
}

/// Generated particle geometry and shader constants for one system.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PrecipitationGeometry {
    /// Billboard orientation selected by the model.
    pub(crate) billboard: PrecipitationBillboard,

    /// Velocity, gravity and timing used by the shader and simulation.
    pub(crate) motion: PrecipitationMotion,

    /// Emitter spawn volume basis in system space.
    pub(crate) spawn: BoxSpawn,

    /// Optional size growth and fade over the particle lifetime.
    pub(crate) grow_fade: Option<PrecipitationGrowFade>,

    /// Model-space placement of the particle-system node.
    pub(crate) placement: PrecipitationTransform,

    /// Wrap bounds in system space.
    pub(crate) bounds: Bounds,

    /// Capped particle count generated for the template.
    pub(crate) particle_count: ParticleCount,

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
        let template =
            Template::from_template(&system.template, system.emitter.parameters.initial_radius)?;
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
            system.emitter.parameters.life_span,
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
            motion: PrecipitationMotion {
                velocity,
                gravity: system.gravity,
                timing: PrecipitationTiming {
                    rotation_speed: system.dynamics.rotation_speed,
                    life_span: system.emitter.parameters.life_span,
                },
            },
            spawn,
            grow_fade: system.grow_fade,
            placement: system.placement,
            bounds,
            particle_count: ParticleCount::new(count),
            vertices,
            indices,
        })
    }
}

/// Box emitter sampling vectors in system space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BoxSpawn {
    /// Whether the emitter volume is a box.
    shape: EmitterShape,

    /// Box centre in system space.
    origin: Position,

    /// Full width vector in system space.
    x: Offset,

    /// Full height vector in system space.
    y: Offset,

    /// Full depth vector in system space.
    z: Offset,
}

impl BoxSpawn {
    /// Builds the zero-sized spawn basis used by non-box emitters.
    const fn empty() -> Self {
        Self {
            shape: EmitterShape::new(false),
            origin: Position::ZERO,
            x: Offset::ZERO,
            y: Offset::ZERO,
            z: Offset::ZERO,
        }
    }

    /// Returns whether the emitter volume is a box.
    #[must_use]
    pub(crate) const fn is_box(self) -> bool {
        self.shape.is_box()
    }

    /// Returns the box centre in system space.
    #[must_use]
    pub(crate) const fn origin(self) -> Position {
        self.origin
    }

    /// Returns the full box width vector in system space.
    #[must_use]
    pub(crate) const fn x(self) -> Offset {
        self.x
    }

    /// Returns the full box height vector in system space.
    #[must_use]
    pub(crate) const fn y(self) -> Offset {
        self.y
    }

    /// Returns the full box-depth vector in system space.
    #[must_use]
    pub(crate) const fn z(self) -> Offset {
        self.z
    }
}

/// Returns the box spawn basis in system space, or zero for other volumes.
fn box_spawn(volume: &PrecipitationVolume) -> BoxSpawn {
    let PrecipitationVolume::Box { transform, size } = volume else {
        return BoxSpawn::empty();
    };
    let scale = transform.scale.value();

    let x = transform.apply_direction(Direction::from_xy(size.width * scale, 0.0));
    let y = transform.apply_direction(Direction::from_xy(0.0, size.height * scale));
    let z = transform.apply_direction(Direction::from_xz(0.0, size.depth * scale));

    BoxSpawn {
        shape: EmitterShape::new(true),
        origin: transform.apply_point(Position::ZERO),
        x: Offset::new(x.x, x.y, x.z),
        y: Offset::new(y.x, y.y, y.z),
        z: Offset::new(z.x, z.y, z.z),
    }
}

/// Samples the initial particle velocity from the emitter's angle parameters.
fn initial_velocity(emitter: &PrecipitationEmitter, random: &mut Random) -> Velocity {
    let parameters = &emitter.parameters;
    let speed = parameters.speed + parameters.speed_variation * (random.unit() - 0.5);
    let declination =
        parameters.declination + parameters.declination_variation * random.symmetric();
    let planar = parameters.planar_angle + parameters.planar_angle_variation * random.symmetric();
    let planar_angle = SinCos::from_angle(planar);
    let declination_angle = SinCos::from_angle(declination);

    Velocity::new(
        declination_angle.sin * planar_angle.cos * speed,
        declination_angle.sin * planar_angle.sin * speed,
        declination_angle.cos * speed,
    )
}
