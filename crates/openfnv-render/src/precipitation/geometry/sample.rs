//! Emitter sampling, random stream and wrap bounds for precipitation.

use std::sync::{Arc, Mutex, OnceLock};

use openfnv_formats_nif::{
    PrecipitationEmitter, PrecipitationMesh, PrecipitationTransform, PrecipitationVolume,
};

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

/// Mask of the 9-bit table index.
const TRIG_TABLE_MASK: u32 = 511;

/// Reciprocal of the trig table size.
const TRIG_TABLE_STEP_FRACTION: f64 = 1.0 / 512.0;

/// Bit-trick constant for the one-step square root approximation.
const INVERSE_SQRT_GUESS: u32 = 0x5f37_59df;

/// Wraps a signed count into zero through `len - 1`.
const HALF_OFFSET: f32 = 0.5;

/// Bounds used for wrapping and depth fade in the vertex shader.
pub(super) struct Bounds {
    /// Minimum corner in system space.
    pub(super) min: [f32; 3],

    /// Maximum corner in system space.
    pub(super) max: [f32; 3],
}

impl Bounds {
    /// Extends the z range through the velocity sweep over one lifetime.
    pub(super) fn extend_z(&mut self, velocity_z: f32, life_span: f32, translation_z: f32) {
        let end = translation_z + velocity_z * life_span;
        self.min[2] = translation_z.min(end);
        self.max[2] = translation_z.max(end);
    }
}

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

/// Returns the quantized sine and cosine table entry for an angle.
pub(crate) fn table_sin_cos(angle: f32) -> (f32, f32) {
    let scale = f64::from(TRIG_TABLE_SIZE as f32) / f64::from(std::f32::consts::TAU);
    let scaled = f64::from(angle) * scale;
    let index = (scaled as i32 as u32 & TRIG_TABLE_MASK) as usize;

    trig_entries()[index]
}

/// Lazily builds the 512 quantized sine and cosine table entries.
fn trig_entries() -> &'static [(f32, f32); TRIG_TABLE_SIZE] {
    static TABLE: OnceLock<[(f32, f32); TRIG_TABLE_SIZE]> = OnceLock::new();

    TABLE.get_or_init(|| {
        let step = f64::from(std::f32::consts::TAU) * TRIG_TABLE_STEP_FRACTION;
        let mut angle = 0.0f32;

        std::array::from_fn(|_| {
            let sin = f64::from(angle).sin() as f32;
            let cos = f64::from(angle).cos() as f32;
            angle = (f64::from(angle) + step) as f32;

            (sin, cos)
        })
    })
}

/// Returns the velocity rotated into system space for an emitter volume.
pub(super) fn volume_velocity(
    volume: &PrecipitationVolume,
    velocity: [f32; 3],
) -> ([f32; 3], PrecipitationTransform) {
    let transform = volume_transform(volume);

    (transform.apply_rotation(velocity), transform)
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

/// Builds the per-system wrap bounds before the z velocity sweep.
pub(super) fn volume_bounds(
    volume: &PrecipitationVolume,
    transform: &PrecipitationTransform,
) -> Bounds {
    let z = transform.translation[2];

    match volume {
        PrecipitationVolume::Box { width, height, .. } => Bounds {
            min: [-width * HALF_OFFSET, -height * HALF_OFFSET, z],
            max: [width * HALF_OFFSET, height * HALF_OFFSET, z],
        },
        PrecipitationVolume::Sphere { radius, .. }
        | PrecipitationVolume::Cylinder { radius, .. } => Bounds {
            min: [-radius, -radius, z],
            max: [*radius, *radius, z],
        },
        PrecipitationVolume::Mesh { mesh, .. } => {
            let center = mesh.bound_center;
            let radius = mesh.bound_radius;

            Bounds {
                min: [center[0] - radius, center[1] - radius, z],
                max: [center[0] + radius, center[1] + radius, z],
            }
        }
    }
}

/// Builds all particle vertices for one template and count.
pub(super) fn sampled_particles(
    random: &mut Random,
    template: &Template,
    emitter: &PrecipitationEmitter,
    transform: &PrecipitationTransform,
    velocity: [f32; 3],
    count: u16,
) -> Option<Vec<PrecipitationVertex>> {
    let mut vertices = Vec::with_capacity(template.positions.len() * usize::from(count));
    let sweep = scale(velocity, emitter.life_span);

    for particle in 0..count {
        let local = sample_volume(random, &emitter.volume, transform)?;
        let phase = random.unit();
        let offset = scale(sweep, phase);
        let seed = add(local, offset);

        for (index, position) in template.positions.iter().enumerate() {
            vertices.push(PrecipitationVertex {
                position: *position,
                seed,
                uv: template.uvs[index],
                particle,
                phase,
            });
        }
    }

    Some(vertices)
}

/// Samples one transformed starting point inside an emitter volume.
fn sample_volume(
    random: &mut Random,
    volume: &PrecipitationVolume,
    transform: &PrecipitationTransform,
) -> Option<[f32; 3]> {
    let point = match volume {
        PrecipitationVolume::Box { width, height, .. } => [
            width * (random.unit() - HALF_OFFSET),
            height * (random.unit() - HALF_OFFSET),
            0.0,
        ],
        PrecipitationVolume::Sphere { radius, .. } => {
            let distance = radius * random.unit();
            let first = random.unit() * std::f32::consts::TAU;
            let second = random.unit() * std::f32::consts::TAU;
            let (first_sin, first_cos) = first.sin_cos();
            let (second_sin, second_cos) = second.sin_cos();

            [
                distance * second_sin * first_cos,
                distance * second_sin * first_sin,
                distance * second_cos,
            ]
        }
        PrecipitationVolume::Cylinder { radius, height, .. } => {
            let distance = radius * random.unit();
            let angle = random.unit() * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();

            [
                distance * cos,
                distance * sin,
                (random.unit() - HALF_OFFSET) * height,
            ]
        }
        PrecipitationVolume::Mesh {
            mesh,
            emission_type,
            ..
        } => {
            let _geometry_draw = random.unit();

            sample_mesh(random, mesh, *emission_type)?
        }
    };

    Some(transform.apply_point(point))
}

/// Samples one point from a mesh emitter's surface.
fn sample_mesh(
    random: &mut Random,
    mesh: &PrecipitationMesh,
    emission_type: u32,
) -> Option<[f32; 3]> {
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
fn sample_vertex(random: &mut Random, mesh: &PrecipitationMesh) -> [f32; 3] {
    let count = mesh.positions.len() as u32;
    let index = (random.draw() as u32 % count) as usize;

    mesh.positions[index]
}

/// Copies the vertices of one triangle.
fn triangle(mesh: &PrecipitationMesh, index: usize) -> Option<[[f32; 3]; 3]> {
    let base = index * 3;
    let a = *mesh.indices.get(base)? as usize;
    let b = *mesh.indices.get(base + 1)? as usize;
    let c = *mesh.indices.get(base + 2)? as usize;

    Some([
        *mesh.positions.get(a)?,
        *mesh.positions.get(b)?,
        *mesh.positions.get(c)?,
    ])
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

        if corners[0] != corners[1] && corners[0] != corners[2] && corners[1] != corners[2] {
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
) -> Option<[f32; 3]> {
    let corners = triangle(mesh, pick_triangle(random, mesh)?)?;
    let center = [
        (corners[0][0] + corners[1][0] + corners[2][0]) / 3.0,
        (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0,
        (corners[0][2] + corners[1][2] + corners[2][2]) / 3.0,
    ];

    if !on_surface {
        return Some(center);
    }

    let factor = fast_sqrt(random.unit());
    let along = random.unit();
    let edge_a = sub(corners[1], corners[0]);
    let edge_b = sub(corners[2], corners[0]);
    let offset = add(scale(sub(scale(edge_b, along), edge_a), factor), corners[0]);

    Some(add(edge_a, offset))
}

/// Samples an edge midpoint or a random point along it.
fn sample_edge(
    random: &mut Random,
    mesh: &PrecipitationMesh,
    random_point: bool,
) -> Option<[f32; 3]> {
    let corners = triangle(mesh, pick_triangle(random, mesh)?)?;
    let choice = random.draw() as u32 % 3;
    let (first, second) = match choice {
        1 => (corners[1], corners[2]),
        2 => (corners[0], corners[2]),
        _ => (corners[0], corners[1]),
    };
    let midpoint = scale(add(first, second), HALF_OFFSET);

    if !random_point {
        return Some(midpoint);
    }

    let share = random.unit();

    Some(add(first, scale(sub(second, first), share)))
}

/// One Newton step of the game's square-root approximation.
fn fast_sqrt(value: f32) -> f32 {
    let guess = f32::from_bits(INVERSE_SQRT_GUESS.wrapping_sub(value.to_bits() >> 1));
    let step = 1.5 - (HALF_OFFSET * value) * guess * guess;
    value * (guess * step)
}

/// Applies a component-wise binary operation to two vectors.
fn zip(left: [f32; 3], right: [f32; 3], operation: impl Fn(f32, f32) -> f32) -> [f32; 3] {
    let mut result = [0.0; 3];

    for index in 0..3 {
        result[index] = operation(left[index], right[index]);
    }

    result
}

/// Adds two vectors.
pub(super) fn add(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    zip(left, right, |a, b| a + b)
}

/// Subtracts two vectors.
fn sub(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    zip(left, right, |a, b| a - b)
}

/// Scales a vector by a scalar.
pub(super) fn scale(vector: [f32; 3], scalar: f32) -> [f32; 3] {
    vector.map(|component| component * scalar)
}
