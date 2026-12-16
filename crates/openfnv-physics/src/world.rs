//! A Rapier world behind project handles.

use std::collections::HashMap;

use openfnv_core::{
    Acceleration, Direction, Extents, FormId, GameUnits, Position, Seconds, Triangle,
};
use rapier3d::prelude::*;

/// Converts a named point into component storage for the Rapier helpers.
fn position_components(point: Position) -> [f32; 3] {
    [point.x, point.y, point.z]
}

/// Converts named extents into component storage for the Rapier helpers.
fn extent_components(extents: Extents) -> [f32; 3] {
    [extents.x, extents.y, extents.z]
}

/// Converts a named direction into component storage for the Rapier helpers.
fn direction_components(direction: Direction) -> [f32; 3] {
    [direction.x, direction.y, direction.z]
}

/// Converts component storage into a named point.
fn point(values: [f32; 3]) -> Position {
    Position::new(values[0], values[1], values[2])
}

/// Converts named positions into component storage for Rapier.
fn game_points(vertices: &[Position]) -> Vec<[f32; 3]> {
    vertices.iter().copied().map(position_components).collect()
}

/// Converts named triangles into component storage for Rapier.
fn game_triangles(triangles: &[Triangle]) -> Vec<[u32; 3]> {
    triangles
        .iter()
        .map(|triangle| [triangle.first, triangle.second, triangle.third])
        .collect()
}

/// A handle to one body in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyHandle {
    /// Index into the world's handle list.
    index: usize,
}

impl BodyHandle {
    /// Returns the creation-order index used to look the Rapier body back up.
    #[must_use]
    pub const fn index(self) -> usize {
        self.index
    }
}

/// A simple Rapier world in the game's Z-up frame.
///
/// Every public point, extent and gravity vector uses the game frame. Rapier
/// sees the same space rotated so that the game's Z axis is its Y axis.
pub struct PhysicsWorld {
    /// Gravity vector in game coordinates.
    gravity: Vector,

    /// Rapier integration parameters advanced each fixed step.
    integration: IntegrationParameters,

    /// Rapier pipeline stepped after integration.
    pipeline: PhysicsPipeline,

    /// Island manager.
    islands: IslandManager,

    /// Rapier BVH-accelerated broad phase.
    pub(crate) broad_phase: BroadPhaseBvh,

    /// Rapier narrow-phase results for the current step.
    pub(crate) narrow_phase: NarrowPhase,

    /// Rapier rigid bodies keyed by handle.
    pub(crate) bodies: RigidBodySet,

    /// Rapier colliders attached to bodies.
    pub(crate) colliders: ColliderSet,

    /// Passed to the pipeline each step; empty until constraints are added.
    impulse_joints: ImpulseJointSet,

    /// Multibody joint storage passed to the pipeline each step.
    multibody_joints: MultibodyJointSet,

    /// Rapier soft bodies, when the scene creates any.
    soft_bodies: SoftBodySet,

    /// Rapier continuous-collision solver.
    ccd: CCDSolver,

    /// Rapier handles in creation order.
    handles: Vec<RigidBodyHandle>,

    /// Bodies built from placed references, keyed by their Rapier handle.
    body_owners: HashMap<RigidBodyHandle, FormId>,
}

impl PhysicsWorld {
    /// Creates an empty world with the given gravity.
    #[must_use]
    pub fn new(gravity: Acceleration) -> Self {
        Self {
            gravity: to_rapier_point([gravity.x, gravity.y, gravity.z]),
            integration: IntegrationParameters::default(),
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad_phase: BroadPhaseBvh::new(),
            narrow_phase: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            soft_bodies: SoftBodySet::new(),
            ccd: CCDSolver::new(),
            handles: Vec::new(),
            body_owners: HashMap::new(),
        }
    }

    /// Adds a fixed box that the solver never moves.
    pub fn add_static_box(&mut self, position: Position, half_extents: Extents) -> BodyHandle {
        self.add_box(
            position_components(position),
            extent_components(half_extents),
            None,
        )
    }

    /// Adds a dynamic box that the solver moves.
    ///
    /// `density` only selects a dynamic body; it is not yet applied to the collider.
    pub fn add_dynamic_box(
        &mut self,
        position: Position,
        half_extents: Extents,
        density: f32,
    ) -> BodyHandle {
        self.add_box(
            position_components(position),
            extent_components(half_extents),
            Some(density),
        )
    }

    /// Builds a fixed or dynamic body from the density option and records its handle.
    fn add_box(
        &mut self,
        position: [f32; 3],
        half_extents: [f32; 3],
        density: Option<f32>,
    ) -> BodyHandle {
        let builder = match density {
            Some(_) => RigidBodyBuilder::dynamic(),
            None => RigidBodyBuilder::fixed(),
        };
        let extents = to_rapier_extents(half_extents);
        let body = self
            .bodies
            .insert(builder.translation(to_rapier_point(position)).build());
        let collider = ColliderBuilder::cuboid(extents[0], extents[1], extents[2]).build();

        self.colliders
            .insert_with_parent(collider, body, &mut self.bodies);

        let index = self.handles.len();
        self.handles.push(body);

        BodyHandle { index }
    }

    /// Adds a fixed convex hull from world-space game vertices.
    ///
    /// The vertices are stored relative to the hull's bounds centre so scene
    /// queries keep small local coordinates far from the world origin.
    ///
    /// Returns `None` when Rapier cannot form a hull from the points.
    pub fn add_static_convex_hull(&mut self, vertices: &[Position]) -> Option<BodyHandle> {
        self.add_static_convex_hull_for(None, &game_points(vertices))
    }

    /// Adds a fixed convex hull owned by a placed reference.
    ///
    /// Aim queries report the owner's FormID for colliders built from references.
    pub fn add_owned_static_convex_hull(
        &mut self,
        owner: FormId,
        vertices: &[Position],
    ) -> Option<BodyHandle> {
        self.add_static_convex_hull_for(Some(owner), &game_points(vertices))
    }

    /// Builds a static hull with an optional placed-reference owner.
    fn add_static_convex_hull_for(
        &mut self,
        owner: Option<FormId>,
        vertices: &[[f32; 3]],
    ) -> Option<BodyHandle> {
        let center = bounds_center(vertices)?;
        let points = rapier_points(vertices, center);
        let shape = ColliderBuilder::convex_hull(&points)?;

        Some(self.add_fixed_shape_at(center, shape, owner))
    }

    /// Adds a fixed sphere owned by a placed reference.
    ///
    /// Returns `None` when the radius is not finite and positive.
    pub fn add_owned_static_sphere(
        &mut self,
        owner: FormId,
        center: Position,
        radius: GameUnits,
    ) -> Option<BodyHandle> {
        let radius = positive_radius(radius)?;

        Some(self.add_fixed_shape_at(
            position_components(center),
            ColliderBuilder::ball(radius),
            Some(owner),
        ))
    }

    /// Adds a fixed capsule owned by a placed reference.
    ///
    /// The endpoints and radius use game coordinates and units. Returns `None`
    /// when the radius is not finite and positive.
    pub fn add_owned_static_capsule(
        &mut self,
        owner: FormId,
        first: Position,
        second: Position,
        radius: GameUnits,
    ) -> Option<BodyHandle> {
        let radius = positive_radius(radius)?;
        let first = position_components(first);
        let second = position_components(second);
        let center = [
            (first[0] + second[0]) * 0.5,
            (first[1] + second[1]) * 0.5,
            (first[2] + second[2]) * 0.5,
        ];
        let local = |point: [f32; 3]| {
            to_rapier_point([
                point[0] - center[0],
                point[1] - center[1],
                point[2] - center[2],
            ])
        };
        let shape = ColliderBuilder::capsule_from_endpoints(local(first), local(second), radius);

        Some(self.add_fixed_shape_at(center, shape, Some(owner)))
    }

    /// Adds a fixed triangle mesh from world-space game vertices.
    ///
    /// The vertices are stored relative to the mesh's bounds centre so scene
    /// queries keep small local coordinates far from the world origin.
    ///
    /// Returns `None` when Rapier rejects the mesh.
    pub fn add_static_trimesh(
        &mut self,
        vertices: &[Position],
        triangles: &[Triangle],
    ) -> Option<BodyHandle> {
        self.add_static_trimesh_for(None, vertices, triangles)
    }

    /// Adds a fixed triangle mesh owned by a placed reference.
    ///
    /// Aim queries report the owner's FormID for colliders built from references.
    pub fn add_owned_static_trimesh(
        &mut self,
        owner: FormId,
        vertices: &[Position],
        triangles: &[Triangle],
    ) -> Option<BodyHandle> {
        self.add_static_trimesh_for(Some(owner), vertices, triangles)
    }

    /// Builds a static triangle mesh with an optional placed-reference owner.
    fn add_static_trimesh_for(
        &mut self,
        owner: Option<FormId>,
        vertices: &[Position],
        triangles: &[Triangle],
    ) -> Option<BodyHandle> {
        let values = game_points(vertices);
        let indices = game_triangles(triangles);
        let center = bounds_center(&values)?;
        let points = rapier_points(&values, center);
        let shape = ColliderBuilder::trimesh(points, indices).ok()?;

        Some(self.add_fixed_shape_at(center, shape, owner))
    }

    /// Returns one body's translation in game coordinates, or `None` for a stale handle.
    #[must_use]
    pub fn body_position(&self, handle: BodyHandle) -> Option<Position> {
        let body = self.handles.get(handle.index)?;
        let position = self.bodies.get(*body)?.translation();

        Some(point(from_rapier_point(position)))
    }

    /// Adds a fixed body at a game-space position with one prepared collider.
    pub(crate) fn add_fixed_shape_at(
        &mut self,
        position: [f32; 3],
        shape: ColliderBuilder,
        owner: Option<FormId>,
    ) -> BodyHandle {
        let body = self.bodies.insert(
            RigidBodyBuilder::fixed()
                .translation(to_rapier_point(position))
                .build(),
        );

        self.colliders
            .insert_with_parent(shape.build(), body, &mut self.bodies);

        if let Some(owner) = owner {
            self.body_owners.insert(body, owner);
        }

        let index = self.handles.len();
        self.handles.push(body);

        BodyHandle { index }
    }

    /// Returns the placed reference that owns a collider, when it has one.
    pub(crate) fn collider_owner(&self, handle: ColliderHandle) -> Option<FormId> {
        let parent = self.colliders.get(handle)?.parent()?;

        self.body_owners.get(&parent).copied()
    }

    /// Returns the number of bodies ever added; bodies are never removed.
    #[must_use]
    pub fn body_count(&self) -> usize {
        self.handles.len()
    }

    /// Updates broad-phase state for scene queries without advancing time.
    pub fn refresh_queries(&mut self) {
        self.step(Seconds::ZERO);
    }

    /// Advances the world by one fixed step of `quantum` seconds.
    pub fn step(&mut self, quantum: Seconds) {
        self.integration.dt = quantum.value();
        self.pipeline.step(
            self.gravity,
            &self.integration,
            &mut self.islands,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            &mut self.soft_bodies,
            &mut self.ccd,
            &(),
            &(),
        );
    }
}

/// Returns the centre of the bounds enclosing the given game-space vertices.
fn bounds_center(vertices: &[[f32; 3]]) -> Option<[f32; 3]> {
    let first = *vertices.first()?;
    let mut min = first;
    let mut max = first;

    for vertex in vertices {
        for axis in 0..3 {
            min[axis] = min[axis].min(vertex[axis]);
            max[axis] = max[axis].max(vertex[axis]);
        }
    }

    Some([
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ])
}

/// Maps game vertices relative to a centre to Rapier points.
fn rapier_points(vertices: &[[f32; 3]], center: [f32; 3]) -> Vec<Vec3> {
    vertices
        .iter()
        .map(|point| {
            to_rapier_point([
                point[0] - center[0],
                point[1] - center[1],
                point[2] - center[2],
            ])
        })
        .collect()
}

/// Maps a game Z-up point to Rapier's Y-up frame.
pub(crate) fn to_rapier_point(point: [f32; 3]) -> Vec3 {
    Vec3::new(point[0], point[2], -point[1])
}

/// Maps a named game-space position into Rapier's Y-up frame.
pub(crate) fn to_rapier_position(position: Position) -> Vec3 {
    to_rapier_point(position_components(position))
}

/// Returns a unit Rapier direction when the game-space direction is non-zero.
pub(crate) fn to_rapier_direction(direction: Direction) -> Option<Vec3> {
    let value = to_rapier_point(direction_components(direction));

    (value.length_squared() > f32::EPSILON).then(|| value.normalize())
}

/// Returns a positive finite radius value, or `None` otherwise.
fn positive_radius(radius: GameUnits) -> Option<f32> {
    let value = radius.value();

    (value.is_finite() && value > 0.0).then_some(value)
}

/// Maps a Rapier Y-up point back to the game frame.
pub(crate) fn from_rapier_point(point: Vec3) -> [f32; 3] {
    [point.x, -point.z, point.y]
}

/// Maps game axis extents to Rapier axes.
fn to_rapier_extents(extents: [f32; 3]) -> [f32; 3] {
    [extents[0], extents[2], extents[1]]
}
