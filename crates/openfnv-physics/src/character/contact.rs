//! Nearby contact gathering and plane projection for character movement.

use rapier3d::parry::bounding_volume::BoundingVolume;
use rapier3d::parry::shape::TriMesh;
use rapier3d::prelude::*;

use crate::character::Character;
use crate::character::triangle::closest_segment_triangle;
use crate::world::PhysicsWorld;

/// Gap kept between the capsule and the world, in game units.
///
/// The skin avoids exact-surface contact so shape casts remain stable while
/// sliding along walls and triangle edges.
/// Assumption to compare with retail: this solver skin is not a measured
/// retail contact gap.
// TODO(#134): confirm contact skin and softening against the oracle.
pub(crate) const CONTACT_SKIN: f32 = 0.1;

/// Maximum climbable slope as the surface normal's up component.
/// Assumption to compare with retail: 45 degrees is a provisional threshold.
// TODO(#134): confirm the slope limit against the oracle.
pub(crate) const SLOPE_COSINE: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Extra reach used when gathering nearby resting contacts, in game units.
/// Assumption to compare with retail: this contact reach is provisional.
// TODO(#134): confirm the contact reach against the oracle.
const CONTACT_MARGIN: f32 = 0.15;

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
    pub(crate) fn add_contact(&mut self, normal: Vector) {
        self.add_plane(normal);

        if normal.y > PLANE_EPSILON && normal.y < SLOPE_COSINE {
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
        let mut rows = [[0.0f32; 4]; 3];

        for row in 0..3 {
            for column in 0..3 {
                rows[row][column] = normals[row].dot(normals[column]);
            }

            rows[row][3] = -remaining.dot(normals[row]);
        }

        let scales = solve_three(rows)?;

        Some(remaining + normals[0] * scales[0] + normals[1] * scales[1] + normals[2] * scales[2])
    }
}

/// Solves the three-by-three system used to project onto three planes.
fn solve_three(mut rows: [[f32; 4]; 3]) -> Option<[f32; 3]> {
    for column in 0..3 {
        let pivot =
            (column..3).max_by(|a, b| rows[*a][column].abs().total_cmp(&rows[*b][column].abs()))?;

        if rows[pivot][column].abs() <= SOLVE_EPSILON {
            return None;
        }

        rows.swap(column, pivot);

        let inverse = 1.0 / rows[column][column];

        for value in &mut rows[column][column..] {
            *value *= inverse;
        }

        for row in 0..3 {
            if row == column {
                continue;
            }

            let factor = rows[row][column];

            for index in column..4 {
                rows[row][index] -= factor * rows[column][index];
            }
        }
    }

    Some([rows[0][3], rows[1][3], rows[2][3]])
}

impl PhysicsWorld {
    /// Gathers nearby contact planes around the character capsule.
    pub(crate) fn nearby_contact_planes(
        &self,
        character: &Character,
        position: Vector,
    ) -> ContactPlanes {
        let pose = Pose::from_translation(position);
        let reach = CONTACT_SKIN + CONTACT_MARGIN;
        let expanded = Capsule::new_y(
            character.config.half_height,
            character.config.radius + reach,
        );
        let filter = QueryFilter::default()
            .exclude_collider(character.collider)
            .exclude_rigid_body(character.body)
            .exclude_sensors();
        let pipeline = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            filter,
        );
        let handles: Vec<ColliderHandle> = pipeline
            .intersect_shape(pose, &expanded)
            .map(|(handle, _)| handle)
            .collect();
        let dispatcher = self.narrow_phase.query_dispatcher();
        let mut planes = ContactPlanes::new();

        for handle in handles {
            let Some(collider) = self.colliders.get(handle) else {
                continue;
            };

            if let Some(trimesh) = collider.shape().as_trimesh() {
                add_trimesh_contacts(character, collider, trimesh, pose, reach, &mut planes);
                continue;
            }

            let relative = pose.inv_mul(collider.position());
            let Ok(Some(contact)) =
                dispatcher.contact(&relative, &character.shape, collider.shape(), reach)
            else {
                continue;
            };

            planes.add_contact(collider.position().rotation * contact.normal2);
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
    let query_aabb = character.shape.compute_aabb(&local_capsule).loosened(reach);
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
        let (on_segment, on_triangle) = closest_segment_triangle(start, end, &triangle);
        let offset = on_segment - on_triangle;
        let distance = offset.length();

        if distance > limit {
            continue;
        }

        let normal = if distance > PLANE_EPSILON {
            offset / distance
        } else {
            let face = (triangle.b - triangle.a).cross(triangle.c - triangle.a);

            if face.length_squared() <= PLANE_EPSILON * PLANE_EPSILON {
                continue;
            }

            let normal = face.normalize();

            if normal.dot(center - triangle.a) >= 0.0 {
                normal
            } else {
                -normal
            }
        };

        planes.add_contact(rotation * normal);
    }
}
