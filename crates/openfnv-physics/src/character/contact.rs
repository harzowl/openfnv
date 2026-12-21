//! Nearby contact gathering and plane projection for character movement.

use rapier3d::parry::bounding_volume::BoundingVolume;
use rapier3d::parry::shape::TriMesh;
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
    let mut rows = [
        [
            system.first_row.first,
            system.first_row.second,
            system.first_row.third,
            system.first_row.rhs,
        ],
        [
            system.second_row.first,
            system.second_row.second,
            system.second_row.third,
            system.second_row.rhs,
        ],
        [
            system.third_row.first,
            system.third_row.second,
            system.third_row.third,
            system.third_row.rhs,
        ],
    ];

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

    Some(PlaneScales {
        first: rows[0][3],
        second: rows[1][3],
        third: rows[2][3],
    })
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
        let closest = SegmentTriangleClosest::closest(start, end, &triangle);
        let offset = closest.on_segment - closest.on_triangle;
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

        planes.add_contact(rotation * normal, character.config.slope_cosine);
    }
}
