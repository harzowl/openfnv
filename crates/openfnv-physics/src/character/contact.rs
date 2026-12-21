//! Nearby contact gathering and plane projection for character movement.

use rapier3d::parry::bounding_volume::BoundingVolume;
use rapier3d::parry::shape::{TriMesh, Triangle};
use rapier3d::prelude::*;

use crate::character::Character;
use crate::character::triangle::SegmentTriangleClosest;
use crate::world::PhysicsWorld;

/// Maximum distinct contact planes kept for one move.
const MAX_CONTACT_PLANES: usize = 12;

/// Tolerance when checking whether a projected move violates a plane.
const PLANE_EPSILON: f32 = 1.0e-4;

/// Threshold below which a matrix pivot is treated as singular.
const SOLVE_EPSILON: f32 = 1.0e-6;

/// Contact planes accumulated while resolving one character move.
pub(crate) struct ContactPlanes {
    /// Unit normals pointing from the contacted surface toward the capsule.
    normals: Vec<Vector>,
}

impl ContactPlanes {
    /// Starts with no contact planes.
    pub(crate) fn new() -> Self {
        Self {
            normals: Vec::new(),
        }
    }

    /// Adds one contact normal and any slope-limiting plane it implies.
    pub(crate) fn add_contact(&mut self, normal: Vector, slope_cosine: f32) {
        self.add_plane(normal);

        if normal.y > PLANE_EPSILON && normal.y < slope_cosine {
            let horizontal = Vector::new(normal.x, 0.0, normal.z);

            if horizontal.length_squared() > PLANE_EPSILON * PLANE_EPSILON {
                self.add_plane(horizontal.normalize());
            }
        }
    }

    /// Returns the nearest movement satisfying every contact plane.
    pub(crate) fn project(&self, remaining: Vector) -> Vector {
        if self.allows(remaining) {
            return remaining;
        }

        let mut best = Vector::ZERO;
        let mut best_distance = remaining.length_squared();
        let count = self.normals.len();

        for first in 0..count {
            self.consider(remaining, &[first], &mut best, &mut best_distance);

            for second in (first + 1)..count {
                self.consider(remaining, &[first, second], &mut best, &mut best_distance);

                for third in (second + 1)..count {
                    self.consider(
                        remaining,
                        &[first, second, third],
                        &mut best,
                        &mut best_distance,
                    );
                }
            }
        }

        best
    }

    /// Adds a plane unless it duplicates an existing plane or exceeds the cap.
    fn add_plane(&mut self, normal: Vector) {
        if self.normals.len() >= MAX_CONTACT_PLANES {
            return;
        }

        if self
            .normals
            .iter()
            .any(|plane| plane.dot(normal) > 1.0 - PLANE_EPSILON)
        {
            return;
        }

        self.normals.push(normal);
    }

    /// Returns whether a movement satisfies every contact plane.
    fn allows(&self, movement: Vector) -> bool {
        self.normals
            .iter()
            .all(|plane| movement.dot(*plane) >= -PLANE_EPSILON)
    }

    /// Keeps a feasible candidate that is closer to the desired movement.
    fn consider(
        &self,
        remaining: Vector,
        chosen: &[usize],
        best: &mut Vector,
        best_distance: &mut f32,
    ) {
        let Some(candidate) = self.equality_projection(remaining, chosen) else {
            return;
        };

        if !self.allows(candidate) {
            return;
        }

        let distance = (candidate - remaining).length_squared();

        if distance < *best_distance {
            *best = candidate;
            *best_distance = distance;
        }
    }

    /// Projects onto the subspace tangent to the chosen planes.
    fn equality_projection(&self, remaining: Vector, chosen: &[usize]) -> Option<Vector> {
        match chosen {
            [first] => {
                let normal = self.normals[*first];

                Some(remaining - normal * remaining.dot(normal))
            }
            [first, second] => self.project_two(remaining, *first, *second),
            [first, second, third] => self.project_three(remaining, *first, *second, *third),
            _ => None,
        }
    }

    /// Projects onto the line where two planes meet.
    fn project_two(&self, remaining: Vector, first: usize, second: usize) -> Option<Vector> {
        let a = self.normals[first];
        let b = self.normals[second];
        let dot = a.dot(b);
        let determinant = 1.0 - dot * dot;

        if determinant.abs() <= SOLVE_EPSILON {
            return None;
        }

        let along_a = remaining.dot(a);
        let along_b = remaining.dot(b);
        let scale_a = (along_b * dot - along_a) / determinant;
        let scale_b = (along_a * dot - along_b) / determinant;

        Some(remaining + a * scale_a + b * scale_b)
    }

    /// Projects onto the point where three planes meet.
    fn project_three(
        &self,
        remaining: Vector,
        first: usize,
        second: usize,
        third: usize,
    ) -> Option<Vector> {
        let normals = [
            self.normals[first],
            self.normals[second],
            self.normals[third],
        ];
        let row = |normal: Vector| PlaneRow {
            first: normal.dot(normals[0]),
            second: normal.dot(normals[1]),
            third: normal.dot(normals[2]),
            rhs: -remaining.dot(normal),
        };
        let system = PlaneSystem {
            first_row: row(normals[0]),
            second_row: row(normals[1]),
            third_row: row(normals[2]),
        };
        let scales = solve_three(system)?;

        Some(
            remaining
                + normals[0] * scales.first
                + normals[1] * scales.second
                + normals[2] * scales.third,
        )
    }
}

/// One equation of the three-plane projection system.
#[derive(Clone, Copy)]
struct PlaneRow {
    /// Coefficient of the first contact plane's normal scale.
    first: f32,

    /// Coefficient of the second contact plane's normal scale.
    second: f32,

    /// Coefficient of the third contact plane's normal scale.
    third: f32,

    /// Negative dot product of the remaining movement with the row's normal.
    rhs: f32,
}

impl PlaneRow {
    /// Returns the augmented coefficient at one elimination column.
    fn coefficient(&self, column: usize) -> f32 {
        match column {
            0 => self.first,
            1 => self.second,
            2 => self.third,
            _ => self.rhs,
        }
    }

    /// Returns one augmented coefficient mutably by elimination column.
    fn coefficient_mut(&mut self, column: usize) -> &mut f32 {
        match column {
            0 => &mut self.first,
            1 => &mut self.second,
            2 => &mut self.third,
            _ => &mut self.rhs,
        }
    }
}

/// The three normal equations solved to project onto three contact planes.
struct PlaneSystem {
    /// Equation generated from the first contact plane normal.
    first_row: PlaneRow,

    /// Equation generated from the second contact plane normal.
    second_row: PlaneRow,

    /// Equation generated from the third contact plane normal.
    third_row: PlaneRow,
}

/// Scales applied to the three plane normals to form the projected point.
struct PlaneScales {
    /// Scale applied to the first contact plane normal.
    first: f32,

    /// Scale applied to the second contact plane normal.
    second: f32,

    /// Scale applied to the third contact plane normal.
    third: f32,
}

/// Solves the three-by-three system used to project onto three planes.
fn solve_three(system: PlaneSystem) -> Option<PlaneScales> {
    let mut rows = [system.first_row, system.second_row, system.third_row];

    for column in 0..3 {
        let pivot = pivot_row(&rows, column)?;
        rows.swap(column, pivot);
        normalize_row(&mut rows[column], column);
        eliminate_column(&mut rows, column);
    }

    Some(PlaneScales {
        first: rows[0].rhs,
        second: rows[1].rhs,
        third: rows[2].rhs,
    })
}

/// Returns the pivot row index for one elimination column.
fn pivot_row(rows: &[PlaneRow], column: usize) -> Option<usize> {
    let pivot = (column..3).max_by(|first, second| {
        rows[*first]
            .coefficient(column)
            .abs()
            .total_cmp(&rows[*second].coefficient(column).abs())
    })?;

    if rows[pivot].coefficient(column).abs() <= SOLVE_EPSILON {
        return None;
    }

    Some(pivot)
}

/// Scales one pivot row so its pivot column becomes one.
fn normalize_row(row: &mut PlaneRow, column: usize) {
    let inverse = 1.0 / row.coefficient(column);

    for index in column..4 {
        *row.coefficient_mut(index) *= inverse;
    }
}

/// Eliminates one pivot column from every other row.
fn eliminate_column(rows: &mut [PlaneRow], column: usize) {
    let pivot_row = rows[column];

    for (row_index, row) in rows.iter_mut().enumerate().take(3) {
        if row_index == column {
            continue;
        }

        let factor = row.coefficient(column);

        for index in column..4 {
            let pivot_value = pivot_row.coefficient(index);
            *row.coefficient_mut(index) -= factor * pivot_value;
        }
    }
}

impl PhysicsWorld {
    /// Gathers nearby contact planes around the character capsule.
    pub(crate) fn nearby_contact_planes(
        &self,
        character: &Character,
        position: Vector,
    ) -> ContactPlanes {
        let pose = Pose::from_translation(position);
        let reach = character.config.contact_skin + character.config.contact_margin;
        let expanded = Capsule::new_y(
            character.config.half_height,
            character.config.radius + reach,
        );
        let filter = QueryFilter::default()
            .exclude_collider(character.body.collider)
            .exclude_rigid_body(character.body.body)
            .exclude_sensors();
        let pipeline = self.scene.query_pipeline(filter);
        let handles: Vec<ColliderHandle> = pipeline
            .intersect_shape(pose, &expanded)
            .map(|(handle, _)| handle)
            .collect();
        let dispatcher = self.scene.narrow_phase.query_dispatcher();
        let mut planes = ContactPlanes::new();

        for handle in handles {
            let Some(collider) = self.scene.colliders.get(handle) else {
                continue;
            };

            if let Some(trimesh) = collider.shape().as_trimesh() {
                add_trimesh_contacts(character, collider, trimesh, pose, reach, &mut planes);
                continue;
            }

            let relative = pose.inv_mul(collider.position());
            let Ok(Some(contact)) =
                dispatcher.contact(&relative, &character.body.shape, collider.shape(), reach)
            else {
                continue;
            };

            planes.add_contact(
                collider.position().rotation * contact.normal2,
                character.config.slope_cosine,
            );
        }

        planes
    }
}

/// Adds contact planes from every triangle within reach of the capsule.
fn add_trimesh_contacts(
    character: &Character,
    collider: &Collider,
    trimesh: &TriMesh,
    pose: Pose,
    reach: f32,
    planes: &mut ContactPlanes,
) {
    let local_capsule = collider.position().inv_mul(&pose);
    let query_aabb = character
        .body
        .shape
        .compute_aabb(&local_capsule)
        .loosened(reach);
    let rotation = collider.position().rotation;
    let half_height = character.config.half_height;
    let radius = character.config.radius;
    let axis = local_capsule.rotation * Vector::Y;
    let center = local_capsule.translation;
    let start = center - axis * half_height;
    let end = center + axis * half_height;
    let limit = radius + reach;

    for triangle_id in trimesh.bvh().intersect_aabb(&query_aabb) {
        if triangle_id as usize >= trimesh.num_triangles() {
            continue;
        }

        let triangle = trimesh.triangle(triangle_id);
        let Some(normal) = trimesh_triangle_normal(&triangle, start, end, center, limit) else {
            continue;
        };

        planes.add_contact(rotation * normal, character.config.slope_cosine);
    }
}

/// Returns the contact normal for one triangle within capsule reach.
fn trimesh_triangle_normal(
    triangle: &Triangle,
    start: Vector,
    end: Vector,
    center: Vector,
    limit: f32,
) -> Option<Vector> {
    let closest = SegmentTriangleClosest::closest(start, end, triangle);
    let offset = closest.on_segment - closest.on_triangle;
    let distance = offset.length();

    if distance > limit {
        return None;
    }

    if distance > PLANE_EPSILON {
        return Some(offset / distance);
    }

    let face = (triangle.b - triangle.a).cross(triangle.c - triangle.a);

    if face.length_squared() <= PLANE_EPSILON * PLANE_EPSILON {
        return None;
    }

    let normal = face.normalize();

    if normal.dot(center - triangle.a) >= 0.0 {
        Some(normal)
    } else {
        Some(-normal)
    }
}
