//! Emitter sampling, random stream and wrap bounds for precipitation.

use std::sync::{Arc, Mutex, OnceLock};

use openfnv_core::{Position, Seconds, Velocity};
use openfnv_formats_nif::{
    PrecipitationEmitter, PrecipitationMesh, PrecipitationTransform, PrecipitationVolume,
};

use super::Bounds;
use super::ParticleSeed;
use super::PrecipitationVertex;
use super::template::Template;

/// Numerical Recipes / MSVC `rand()` multiplier.
const RAND_MULTIPLIER: u32 = 214_013;

/// MSVC `rand()` increment.
const RAND_INCREMENT: u32 = 2_531_011;

/// Maximum value produced by MSVC `rand()`.
const RAND_MAX: f64 = 32767.0;

/// Number of entries in Gamebryo's sine and cosine tables.
const TRIG_TABLE_SIZE: usize = 512;

/// Mask of the 9-bit Gamebryo trig-table index.
///
/// The angle-to-table conversion is reduced with this mask before indexing the
/// 512-entry table.
const TRIG_TABLE_MASK: u32 = 511;

/// Reciprocal of the trig table size.
const TRIG_TABLE_STEP_FRACTION: f64 = 1.0 / 512.0;

/// Bit-trick constant for the one-step square root approximation.
const INVERSE_SQRT_GUESS: u32 = 0x5f37_59df;

/// Wraps a signed count into zero through `len - 1`.
const HALF_OFFSET: f32 = 0.5;

/// Microsoft C runtime default seed for the shared process random stream.
pub(crate) const CRT_RANDOM_SEED: u32 = 1;

/// Shared MSVC-style random stream used for particle setup.
#[derive(Clone)]
pub(crate) struct Random {
    /// Generator state shared by every handle to the process stream.
    state: Arc<Mutex<u32>>,
}

impl Default for Random {
    fn default() -> Self {
        Self::new(CRT_RANDOM_SEED)
    }
}

impl Random {
    /// Starts an independent stream with a seed.
    pub(crate) fn new(seed: u32) -> Self {
        Self {
            state: Arc::new(Mutex::new(seed)),
        }
    }

    /// Returns another handle to the same shared stream.
    pub(crate) fn fork(&self) -> Self {
        Self::clone(self)
    }

    /// Advances the shared state and returns its new value.
    fn next_state(&mut self) -> u32 {
        let mut state = match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *state = state
            .wrapping_mul(RAND_MULTIPLIER)
            .wrapping_add(RAND_INCREMENT);

        *state
    }

    /// Draws one raw value in `0..=32767`.
    pub(crate) fn draw(&mut self) -> i32 {
        ((self.next_state() >> 16) & 0x7fff) as i32
    }

    /// Draws `rand() / 32767` stored as a float.
    pub(crate) fn unit(&mut self) -> f32 {
        (f64::from(self.draw()) / RAND_MAX) as f32
    }

    /// Draws `2 * rand() / 32767 - 1` stored as a float.
    pub(crate) fn symmetric(&mut self) -> f32 {
        let value = f64::from(self.draw());

        ((value + value) / RAND_MAX - 1.0) as f32
    }
}

/// One quantized sine and cosine pair from the Gamebryo trig table.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SinCos {
    /// Quantized sine of the table angle.
    pub(crate) sin: f32,

    /// Quantized cosine of the table angle.
    pub(crate) cos: f32,
}

impl SinCos {
    /// Returns the quantized sine and cosine table entry for an angle.
    pub(crate) fn from_angle(angle: f32) -> Self {
        let scale = f64::from(TRIG_TABLE_SIZE as f32) / f64::from(std::f32::consts::TAU);
        let scaled = f64::from(angle) * scale;
        let index = (scaled as i32 as u32 & TRIG_TABLE_MASK) as usize;

        trig_entries()[index]
    }
}

/// Lazily builds the 512 quantized sine and cosine table entries.
fn trig_entries() -> &'static [SinCos] {
    static TABLE: OnceLock<[SinCos; TRIG_TABLE_SIZE]> = OnceLock::new();

    TABLE.get_or_init(|| {
        let step = f64::from(std::f32::consts::TAU) * TRIG_TABLE_STEP_FRACTION;
        let mut angle = 0.0f32;

        std::array::from_fn(|_| {
            let sin = f64::from(angle).sin() as f32;
            let cos = f64::from(angle).cos() as f32;
            angle = (f64::from(angle) + step) as f32;

            SinCos { sin, cos }
        })
    })
}

/// Velocity rotated into system space together with its emitter transform.
pub(super) struct EmitterMotion {
    /// Source velocity rotated into system space.
    pub(super) velocity: Velocity,

    /// Emitter-to-system transform that produced the rotation.
    pub(super) transform: PrecipitationTransform,
}

impl EmitterMotion {
    /// Returns the velocity rotated into system space for an emitter volume.
    pub(super) fn from_volume(volume: &PrecipitationVolume, velocity: Velocity) -> Self {
        let transform = volume_transform(volume);

        Self {
            velocity: transform.apply_velocity(velocity),
            transform,
        }
    }
}

/// Returns the emitter-to-system transform for a volume.
fn volume_transform(volume: &PrecipitationVolume) -> PrecipitationTransform {
    match volume {
        PrecipitationVolume::Box { transform, .. }
        | PrecipitationVolume::Sphere { transform, .. }
        | PrecipitationVolume::Cylinder { transform, .. }
        | PrecipitationVolume::Mesh { transform, .. } => *transform,
    }
}

impl Bounds {
    /// Builds the per-system wrap bounds before the z velocity sweep.
    pub(super) fn from_volume(
        volume: &PrecipitationVolume,
        transform: &PrecipitationTransform,
    ) -> Self {
        let z = transform.translation.z;

        match volume {
            PrecipitationVolume::Box { size, .. } => Self {
                min: Position::new(-size.width * HALF_OFFSET, -size.height * HALF_OFFSET, z),
                max: Position::new(size.width * HALF_OFFSET, size.height * HALF_OFFSET, z),
            },
            PrecipitationVolume::Sphere { radius, .. } => {
                let radius = radius.value();

                Self {
                    min: Position::new(-radius, -radius, z),
                    max: Position::new(radius, radius, z),
                }
            }
            PrecipitationVolume::Cylinder { dimensions, .. } => {
                let radius = dimensions.radius;

                Self {
                    min: Position::new(-radius, -radius, z),
                    max: Position::new(radius, radius, z),
                }
            }
            PrecipitationVolume::Mesh { mesh, .. } => {
                let center = mesh.bounds.center;
                let radius = mesh.bounds.radius.value();

                Self {
                    min: Position::new(center.x - radius, center.y - radius, z),
                    max: Position::new(center.x + radius, center.y + radius, z),
                }
            }
        }
    }
}

impl PrecipitationVertex {
    /// Builds all particle vertices for one template and count.
    pub(super) fn sample_all(
        random: &mut Random,
        template: &Template,
        emitter: &PrecipitationEmitter,
        transform: &PrecipitationTransform,
        velocity: Velocity,
        count: u16,
    ) -> Option<Vec<Self>> {
        let mut vertices = Vec::with_capacity(template.positions.len() * usize::from(count));
        let sweep = velocity.displacement_over(Seconds::new(emitter.parameters.life_span));

        for particle in 0..count {
            let local = sample_volume(random, &emitter.volume, transform)?;
            let phase = random.unit();
            let offset = sweep.scaled(phase);
            let seed = local.offset_by(offset);

            for (index, position) in template.positions.iter().enumerate() {
                vertices.push(Self {
                    position: *position,
                    seed,
                    uv: template.uvs[index],
                    particle_seed: ParticleSeed::new(particle, phase),
                });
            }
        }

        Some(vertices)
    }
}

/// Samples one transformed starting point inside an emitter volume.
fn sample_volume(
    random: &mut Random,
    volume: &PrecipitationVolume,
    transform: &PrecipitationTransform,
) -> Option<Position> {
    let point = match volume {
        PrecipitationVolume::Box { size, .. } => Position::from_xy(
            size.width * (random.unit() - HALF_OFFSET),
            size.height * (random.unit() - HALF_OFFSET),
        ),
        PrecipitationVolume::Sphere { radius, .. } => {
            let distance = radius.value() * random.unit();
            let first = random.unit() * std::f32::consts::TAU;
            let second = random.unit() * std::f32::consts::TAU;
            let (first_sin, first_cos) = first.sin_cos();
            let (second_sin, second_cos) = second.sin_cos();

            Position::new(
                distance * second_sin * first_cos,
                distance * second_sin * first_sin,
                distance * second_cos,
            )
        }
        PrecipitationVolume::Cylinder { dimensions, .. } => {
            let distance = dimensions.radius * random.unit();
            let angle = random.unit() * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();

            Position::new(
                distance * cos,
                distance * sin,
                (random.unit() - HALF_OFFSET) * dimensions.height,
            )
        }
        PrecipitationVolume::Mesh { mesh, emission, .. } => {
            let _geometry_draw = random.unit();

            sample_mesh(random, mesh, emission.emission_type())?
        }
    };

    Some(transform.apply_point(point))
}

/// Samples one point from a mesh emitter's surface.
fn sample_mesh(
    random: &mut Random,
    mesh: &PrecipitationMesh,
    emission_type: u32,
) -> Option<Position> {
    if mesh.positions.is_empty() {
        return None;
    }

    match emission_type {
        1 | 3 => sample_face(random, mesh, emission_type == 3),
        2 | 4 => sample_edge(random, mesh, emission_type == 4),
        _ => Some(sample_vertex(random, mesh)),
    }
}

/// Picks a random vertex from the mesh.
fn sample_vertex(random: &mut Random, mesh: &PrecipitationMesh) -> Position {
    let count = mesh.positions.len() as u32;
    let index = (random.draw() as u32 % count) as usize;

    mesh.positions[index]
}

/// Three resolved vertex positions for one mesh emitter triangle.
struct MeshTriangle {
    /// First triangle corner, in mesh index order.
    first: Position,

    /// Second triangle corner, in mesh index order.
    second: Position,

    /// Third triangle corner, in mesh index order.
    third: Position,
}

/// Copies the vertices of one triangle.
fn triangle(mesh: &PrecipitationMesh, index: usize) -> Option<MeshTriangle> {
    let base = index * 3;
    let a = *mesh.indices.get(base)? as usize;
    let b = *mesh.indices.get(base + 1)? as usize;
    let c = *mesh.indices.get(base + 2)? as usize;

    Some(MeshTriangle {
        first: *mesh.positions.get(a)?,
        second: *mesh.positions.get(b)?,
        third: *mesh.positions.get(c)?,
    })
}

/// Picks a non-degenerate triangle index for face and edge sampling.
fn pick_triangle(random: &mut Random, mesh: &PrecipitationMesh) -> Option<usize> {
    let count = mesh.indices.len() / 3;

    if count == 0 {
        return None;
    }

    let mut index = (random.draw() as u32 % count as u32) as usize;

    for _ in 0..6 {
        let corners = triangle(mesh, index)?;

        if corners.first != corners.second
            && corners.first != corners.third
            && corners.second != corners.third
        {
            return Some(index);
        }

        index += 1;

        if index >= count {
            index = 0;
        }
    }

    Some(index)
}

/// Samples a face centroid or a random point on the triangle.
fn sample_face(
    random: &mut Random,
    mesh: &PrecipitationMesh,
    on_surface: bool,
) -> Option<Position> {
    let corners = triangle(mesh, pick_triangle(random, mesh)?)?;
    let center = Position::new(
        (corners.first.x + corners.second.x + corners.third.x) / 3.0,
        (corners.first.y + corners.second.y + corners.third.y) / 3.0,
        (corners.first.z + corners.second.z + corners.third.z) / 3.0,
    );

    if !on_surface {
        return Some(center);
    }

    let factor = fast_sqrt(random.unit());
    let along = random.unit();
    let edge_a = corners.first.offset_to(corners.second);
    let edge_b = corners.first.offset_to(corners.third);
    let inside = edge_b
        .scaled(along)
        .plus(edge_a.scaled(-1.0))
        .scaled(factor);
    let offset = corners.first.offset_by(inside);

    Some(offset.offset_by(edge_a))
}

/// Samples an edge midpoint or a random point along it.
fn sample_edge(
    random: &mut Random,
    mesh: &PrecipitationMesh,
    random_point: bool,
) -> Option<Position> {
    let corners = triangle(mesh, pick_triangle(random, mesh)?)?;
    let choice = random.draw() as u32 % 3;
    let (first, second) = match choice {
        1 => (corners.second, corners.third),
        2 => (corners.first, corners.third),
        _ => (corners.first, corners.second),
    };
    let midpoint = Position::new(
        (first.x + second.x) * HALF_OFFSET,
        (first.y + second.y) * HALF_OFFSET,
        (first.z + second.z) * HALF_OFFSET,
    );

    if !random_point {
        return Some(midpoint);
    }

    let share = random.unit();
    let displacement = first.offset_to(second).scaled(share);

    Some(first.offset_by(displacement))
}

/// One Newton step of the game's square-root approximation.
fn fast_sqrt(value: f32) -> f32 {
    let guess = f32::from_bits(INVERSE_SQRT_GUESS.wrapping_sub(value.to_bits() >> 1));
    let step = 1.5 - (HALF_OFFSET * value) * guess * guess;

    value * (guess * step)
}
