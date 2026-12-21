//! CPU simulation for gravity-driven standard particle systems.
//!
//! Standard particle systems update per frame with semi-implicit gravity and
//! integrate position from the updated velocity with the elapsed frame step.
//! The simulation also spawns each particle through the retail emitter draw
//! order and rewrites mesh order far-to-near along the camera view direction.

use std::collections::VecDeque;

use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use openfnv_core::{Acceleration, Direction, Extents, Position, Seconds, Velocity};
use openfnv_formats_nif::{
    PrecipitationEmitter, PrecipitationSystem, PrecipitationTransform, PrecipitationVolume,
};

use super::geometry::{PrecipitationGeometry, Random, SinCos};

/// Retail frame-step upper bound in seconds.
const MAX_FRAME_SECONDS: f32 = 0.166;

/// Smallest lifetime accepted for a spawned particle.
const MIN_LIFETIME: f32 = 0.0001;

/// Maximum frame-step history retained for new-root prewarming, in seconds.
const MAX_HISTORY_SECONDS: f32 = 60.0;

/// Returns a frame step clamped to the retail time-step range.
pub(crate) fn clamped_frame_seconds(frame_seconds: f32) -> f32 {
    if frame_seconds.is_finite() {
        frame_seconds.clamp(0.0, MAX_FRAME_SECONDS)
    } else {
        0.0
    }
}

/// Recorded frame-step history used to prewarm newly spawned particle systems.
#[derive(Clone, Default)]
pub(crate) struct FrameHistory {
    /// Frame steps in chronological order.
    steps: VecDeque<f32>,

    /// Sum of the retained steps in seconds.
    total: f32,
}

impl FrameHistory {
    /// Records one frame step, dropping the oldest history past the bound.
    pub(crate) fn record(&mut self, frame_seconds: f32) {
        let step = clamped_frame_seconds(frame_seconds);

        if step <= 0.0 {
            return;
        }

        self.steps.push_back(step);
        self.total += step;

        while self.total > MAX_HISTORY_SECONDS {
            let Some(oldest) = self.steps.pop_front() else {
                self.total = 0.0;
                break;
            };
            self.total -= oldest;
        }
    }

    /// Returns the retained steps in chronological order.
    fn steps(&self) -> &VecDeque<f32> {
        &self.steps
    }
}

/// One simulated standard particle.
#[derive(Clone, Copy)]
struct Particle {
    /// Position in system space.
    position: Position,

    /// Linear velocity in system space.
    velocity: Velocity,

    /// Current age in seconds.
    age: f32,

    /// Lifetime in seconds.
    life: f32,

    /// Radius divided by the template's initial radius.
    radius_scale: f32,
}

/// Mutable particle state for one spawned standard-particle system.
pub(crate) struct StandardSimulation {
    /// Live particle states in particle-index order.
    particles: Vec<Particle>,

    /// Emitter parameters copied from the parsed system.
    emitter: PrecipitationEmitter,

    /// Emitter-to-system transform for spawn positions and velocities.
    volume_transform: PrecipitationTransform,

    /// Box width, height and depth copied from a box emitter volume.
    ///
    /// Used only when `box_emitter` is true; other volumes leave it zeroed.
    box_size: Extents,

    /// Whether the emitter volume is a box.
    box_emitter: bool,

    /// Constant acceleration in system space.
    gravity: Acceleration,

    /// Template local triangle indices for one particle.
    template_indices: Vec<u32>,

    /// Vertex count of one template copy.
    vertices_per_particle: usize,

    /// Shared process random stream used for per-spawn draws.
    random: Random,
}

impl StandardSimulation {
    /// Builds initial particle states for one generated gravity system.
    pub(crate) fn new(
        system: &PrecipitationSystem,
        geometry: &PrecipitationGeometry,
        random: Random,
    ) -> Option<Self> {
        let count = usize::from(geometry.particle_count);

        if count == 0 || !geometry.vertices.len().is_multiple_of(count) {
            return None;
        }

        let vertices_per_particle = geometry.vertices.len() / count;
        let template_len = geometry.indices.len() / count;
        let template_indices = geometry.indices.get(..template_len)?.to_vec();
        let volume = box_volume(&system.emitter.volume);
        let gravity = system.gravity;
        let mut simulation = Self {
            particles: Vec::with_capacity(count),
            emitter: system.emitter.clone(),
            volume_transform: volume.transform,
            box_size: volume.size,
            box_emitter: volume.is_box,
            gravity,
            template_indices,
            vertices_per_particle,
            random,
        };

        for particle in 0..count {
            let mut state = simulation.spawn_particle();
            let phase = geometry.vertices[particle * vertices_per_particle].phase;
            state.age = phase * state.life;
            simulation.particles.push(state);
        }

        Some(simulation)
    }

    /// Advances the initial particles to the lifetime phase assigned by the model.
    ///
    /// Retail particle systems keep existing while disabled or unused, so a
    /// model that becomes visible mid-session already has particles spread over
    /// their flight path instead of all starting at the emitter on the first
    /// frame. Integrate each initial spawn from birth to its phase age using
    /// the recorded frame-step history before this root spawned.
    pub(crate) fn prewarm(&mut self, history: &FrameHistory) {
        let steps = history.steps();

        for particle in &mut self.particles {
            let mut remaining = particle.age;
            let mut start = steps.len();
            let mut first_step = 0.0f32;

            while start > 0 && remaining > 0.0 {
                start -= 1;

                let step = steps[start];

                if step <= remaining {
                    remaining -= step;
                    first_step = step;
                } else {
                    first_step = remaining;
                    remaining = 0.0;
                }
            }

            let oldest = steps
                .get(start)
                .or_else(|| steps.front())
                .copied()
                .unwrap_or(0.0);

            if remaining > 0.0 && oldest > 0.0 {
                let mut missing = remaining;

                while missing > 0.0 {
                    let step = missing.min(oldest);
                    integrate(particle, self.gravity, step);
                    missing -= step;
                }
            }

            if start < steps.len() {
                integrate(particle, self.gravity, first_step);

                for &step in steps.iter().skip(start + 1) {
                    integrate(particle, self.gravity, step);
                }
            }
        }
    }

    /// Advances all particles, writes seeds and phases, and sorts indices.
    pub(crate) fn update(
        &mut self,
        frame_seconds: f32,
        view_direction: Direction,
        mesh: &mut Mesh,
    ) {
        let delta = clamped_frame_seconds(frame_seconds);

        for index in 0..self.particles.len() {
            let mut particle = self.particles[index];
            integrate(&mut particle, self.gravity, delta);
            particle.age += delta;

            while particle.age >= particle.life {
                let overflow = particle.age - particle.life;
                particle = self.spawn_particle();
                particle.age = overflow;
            }

            self.particles[index] = particle;
        }

        self.write_mesh(mesh);
        self.sort_mesh(view_direction, mesh);
    }

    /// Draws one particle through the retail emitter random order.
    fn spawn_particle(&mut self) -> Particle {
        let emitter = self.emitter.clone();
        let life = emitter.life_span + (self.random.unit() - 0.5) * emitter.life_span_variation;
        let life = life.max(MIN_LIFETIME);
        let speed = emitter.speed + (self.random.unit() - 0.5) * emitter.speed_variation;
        let declination =
            emitter.declination + emitter.declination_variation * self.random.symmetric();
        let planar =
            emitter.planar_angle + emitter.planar_angle_variation * self.random.symmetric();
        let planar_angle = SinCos::from_angle(planar);
        let declination_angle = SinCos::from_angle(declination);
        let direction = Velocity::new(
            declination_angle.sin * planar_angle.cos * speed,
            declination_angle.sin * planar_angle.sin * speed,
            declination_angle.cos * speed,
        );
        let velocity = self.volume_transform.apply_velocity(direction);
        let position = self.spawn_position();
        let radius =
            emitter.initial_radius + emitter.initial_radius_variation * self.random.symmetric();
        let _texture = self.random.draw();
        let base = if emitter.initial_radius.abs() > f32::EPSILON {
            emitter.initial_radius
        } else {
            1.0
        };

        Particle {
            position,
            velocity,
            age: 0.0,
            life,
            radius_scale: (radius / base).max(0.0),
        }
    }

    /// Samples one emitter spawn point after the direction draws.
    fn spawn_position(&mut self) -> Position {
        if self.box_emitter {
            let x = self.random.unit();
            let y = self.random.unit();
            let z = self.random.unit();
            let point = Position::new(
                (z - 0.5) * self.box_size.x,
                (y - 0.5) * self.box_size.y,
                (x - 0.5) * self.box_size.z,
            );

            return self.volume_transform.apply_point(point);
        }

        self.volume_transform.apply_point(Position::ZERO)
    }

    /// Rewrites mesh seed and particle attributes from the live states.
    fn write_mesh(&self, mesh: &mut Mesh) {
        let verts = self.vertices_per_particle;
        let particle_count = self.particles.len();

        if let Some(VertexAttributeValues::Float32x3(values)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        {
            for (index, particle) in self.particles.iter().enumerate() {
                let start = index * verts;

                for value in values.iter_mut().skip(start).take(verts) {
                    *value = [
                        particle.position.x,
                        particle.position.y,
                        particle.position.z,
                    ];
                }
            }
        }

        if let Some(VertexAttributeValues::Float32x4(values)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            let total = particle_count * verts;

            if values.len() >= total {
                for (index, particle) in self.particles.iter().enumerate() {
                    let phase = (particle.age / particle.life).clamp(0.0, 1.0);
                    let start = index * verts;

                    for value in values.iter_mut().skip(start).take(verts) {
                        *value = [index as f32, phase, particle.radius_scale, 1.0];
                    }
                }
            }
        }
    }

    /// Rewrites triangle indices in descending view depth order.
    fn sort_mesh(&self, view_direction: Direction, mesh: &mut Mesh) {
        let mut order: Vec<usize> = (0..self.particles.len()).collect();
        order.sort_by(|left, right| {
            let left_depth = dot(self.particles[*left].position, view_direction);
            let right_depth = dot(self.particles[*right].position, view_direction);

            right_depth
                .total_cmp(&left_depth)
                .then_with(|| left.cmp(right))
        });

        let verts = self.vertices_per_particle as u32;
        let mut indices = Vec::with_capacity(order.len() * self.template_indices.len());

        for particle in order {
            let base = particle as u32 * verts;

            for local in &self.template_indices {
                indices.push(base + local);
            }
        }

        if let Some(Indices::U32(buffer)) = mesh.indices_mut() {
            buffer.clear();
            buffer.extend_from_slice(&indices);
        }
    }
}

/// Box transform and dimensions selected for a precipitation volume.
struct BoxVolume {
    /// Whether the volume is a box emitter.
    is_box: bool,

    /// Emitter-to-system transform for the volume.
    transform: PrecipitationTransform,

    /// Box width, height and depth, or zero for non-box volumes.
    size: Extents,
}

/// Returns box transform and dimensions for a box emitter volume.
fn box_volume(volume: &PrecipitationVolume) -> BoxVolume {
    match volume {
        PrecipitationVolume::Box {
            transform,
            width,
            height,
            depth,
        } => BoxVolume {
            is_box: true,
            transform: *transform,
            size: Extents::new(*width, *height, *depth),
        },
        PrecipitationVolume::Sphere { transform, .. }
        | PrecipitationVolume::Cylinder { transform, .. }
        | PrecipitationVolume::Mesh { transform, .. } => BoxVolume {
            is_box: false,
            transform: *transform,
            size: Extents::new(0.0, 0.0, 0.0),
        },
    }
}

/// Returns a dot product between a particle position and a view direction.
fn dot(point: Position, direction: Direction) -> f32 {
    point.x * direction.x + point.y * direction.y + point.z * direction.z
}

/// Applies one semi-implicit integration step to a particle.
fn integrate(particle: &mut Particle, gravity: Acceleration, step: f32) {
    let change = gravity.velocity_change(Seconds::new(step));
    particle.velocity = Velocity::new(
        particle.velocity.x + change.x,
        particle.velocity.y + change.y,
        particle.velocity.z + change.z,
    );

    let step_offset = particle.velocity.displacement_over(Seconds::new(step));
    particle.position = particle.position.offset_by(step_offset);
}

#[cfg(test)]
mod tests;
