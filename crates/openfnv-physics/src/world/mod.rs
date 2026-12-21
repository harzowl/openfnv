//! A Rapier world behind project handles.

use openfnv_core::{
    Acceleration, Direction, Extents, FormId, GameUnits, Position, Seconds, Triangle,
};
use rapier3d::prelude::*;

mod registry;

use registry::BodyRegistry;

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

/// Rapier simulation sets and pipeline stepped each fixed step.
pub(crate) struct RapierScene {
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
}

impl RapierScene {
    /// Creates an empty Rapier scene with the given gravity.
    fn new(gravity: Acceleration) -> Self {
        Self {
            gravity: to_rapier_acceleration(gravity),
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
        }
    }

    /// Advances the Rapier simulation by one step of `quantum` seconds.
    fn step(&mut self, quantum: Seconds) {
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

    /// Builds a scene query pipeline with the supplied filter.
    pub(crate) fn query_pipeline<'a>(&'a self, filter: QueryFilter<'a>) -> QueryPipeline<'a> {
        self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            filter,
        )
    }
}

/// A simple Rapier world in the game's Z-up frame.
///
/// Every public point, extent and gravity vector uses the game frame. Rapier
/// sees the same space rotated so that the game's Z axis is its Y axis.
pub struct PhysicsWorld {
    /// Rapier simulation sets and pipeline.
    pub(crate) scene: RapierScene,

    /// Creation-order body handles and reference owners.
    registry: BodyRegistry,
}

impl PhysicsWorld {
    /// Creates an empty world with the given gravity.
    #[must_use]
    pub fn new(gravity: Acceleration) -> Self {
        Self {
            scene: RapierScene::new(gravity),
            registry: BodyRegistry::new(),
        }
    }

    /// Adds a fixed box that the solver never moves.
    pub fn add_static_box(&mut self, position: Position, half_extents: Extents) -> BodyHandle {
        self.add_box(position, half_extents, None)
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
        self.add_box(position, half_extents, Some(density))
    }

    /// Builds a fixed or dynamic body from the density option and records its handle.
    fn add_box(
        &mut self,
        position: Position,
        half_extents: Extents,
        density: Option<f32>,
    ) -> BodyHandle {
        let builder = match density {
            Some(_) => RigidBodyBuilder::dynamic(),
            None => RigidBodyBuilder::fixed(),
        };
        let extents = to_rapier_extents(half_extents);
        let body = self
            .scene
            .bodies
            .insert(builder.translation(to_rapier_point(position)).build());
        let collider = ColliderBuilder::cuboid(extents.x, extents.y, extents.z).build();

        self.scene
            .colliders
            .insert_with_parent(collider, body, &mut self.scene.bodies);

        self.registry.record(body)
    }

    /// Adds a fixed convex hull from world-space game vertices.
    ///
    /// The vertices are stored relative to the hull's bounds centre so scene
    /// queries keep small local coordinates far from the world origin.
    ///
    /// Returns `None` when Rapier cannot form a hull from the points.
    pub fn add_static_convex_hull(&mut self, vertices: &[Position]) -> Option<BodyHandle> {
        self.add_static_convex_hull_for(None, vertices)
    }

    /// Adds a fixed convex hull owned by a placed reference.
    ///
    /// Aim queries report the owner's FormID for colliders built from references.
    pub fn add_owned_static_convex_hull(
        &mut self,
        owner: FormId,
        vertices: &[Position],
    ) -> Option<BodyHandle> {
        self.add_static_convex_hull_for(Some(owner), vertices)
    }

    /// Builds a static hull with an optional placed-reference owner.
    fn add_static_convex_hull_for(
        &mut self,
        owner: Option<FormId>,
        vertices: &[Position],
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

        Some(self.add_fixed_shape_at(center, ColliderBuilder::ball(radius), Some(owner)))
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
        let center = Position::new(
            (first.x + second.x) * 0.5,
            (first.y + second.y) * 0.5,
            (first.z + second.z) * 0.5,
        );
        let local = |point: Position| {
            to_rapier_point(Position::new(
                point.x - center.x,
                point.y - center.y,
                point.z - center.z,
            ))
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
        let center = bounds_center(vertices)?;
        let points = rapier_points(vertices, center);
        let indices = triangles
            .iter()
            .map(|triangle| [triangle.first, triangle.second, triangle.third])
            .collect();
        let shape = ColliderBuilder::trimesh(points, indices).ok()?;

        Some(self.add_fixed_shape_at(center, shape, owner))
    }

    /// Returns one body's translation in game coordinates, or `None` for a stale handle.
    #[must_use]
    pub fn body_position(&self, handle: BodyHandle) -> Option<Position> {
        let body = self.registry.rapier_body(handle)?;
        let position = self.scene.bodies.get(body)?.translation();

        Some(from_rapier_point(position))
    }

    /// Adds a fixed body at a game-space position with one prepared collider.
    pub(crate) fn add_fixed_shape_at(
        &mut self,
        position: Position,
        shape: ColliderBuilder,
        owner: Option<FormId>,
    ) -> BodyHandle {
        let body = self.scene.bodies.insert(
            RigidBodyBuilder::fixed()
                .translation(to_rapier_point(position))
                .build(),
        );

        self.scene
            .colliders
            .insert_with_parent(shape.build(), body, &mut self.scene.bodies);

        if let Some(owner) = owner {
            self.registry.set_owner(body, owner);
        }

        self.registry.record(body)
    }

    /// Returns the placed reference that owns a collider, when it has one.
    pub(crate) fn collider_owner(&self, handle: ColliderHandle) -> Option<FormId> {
        let parent = self.scene.colliders.get(handle)?.parent()?;

        self.registry.owner(parent)
    }

    /// Returns the number of bodies ever added; bodies are never removed.
    #[must_use]
    pub fn body_count(&self) -> usize {
        self.registry.count()
    }

    /// Updates broad-phase state for scene queries without advancing time.
    pub fn refresh_queries(&mut self) {
        self.step(Seconds::ZERO);
    }

    /// Advances the world by one fixed step of `quantum` seconds.
    pub fn step(&mut self, quantum: Seconds) {
        self.scene.step(quantum);
    }
}

/// Returns the centre of the bounds enclosing the given game-space vertices.
fn bounds_center(vertices: &[Position]) -> Option<Position> {
    let first = *vertices.first()?;
    let mut min = first;
    let mut max = first;

    for vertex in vertices {
        min = Position::new(
            min.x.min(vertex.x),
            min.y.min(vertex.y),
            min.z.min(vertex.z),
        );
        max = Position::new(
            max.x.max(vertex.x),
            max.y.max(vertex.y),
            max.z.max(vertex.z),
        );
    }

    Some(Position::new(
        (min.x + max.x) * 0.5,
        (min.y + max.y) * 0.5,
        (min.z + max.z) * 0.5,
    ))
}

/// Maps game vertices relative to a centre to Rapier points.
fn rapier_points(vertices: &[Position], center: Position) -> Vec<Vec3> {
    vertices
        .iter()
        .map(|point| {
            to_rapier_point(Position::new(
                point.x - center.x,
                point.y - center.y,
                point.z - center.z,
            ))
        })
        .collect()
}

/// Maps a game Z-up position to Rapier's Y-up frame.
pub(crate) fn to_rapier_point(point: Position) -> Vec3 {
    Vec3::new(point.x, point.z, -point.y)
}

/// Maps a game-frame acceleration to Rapier's Y-up frame.
fn to_rapier_acceleration(acceleration: Acceleration) -> Vec3 {
    Vec3::new(acceleration.x, acceleration.z, -acceleration.y)
}

/// Returns a unit Rapier direction when the game-space direction is non-zero.
pub(crate) fn to_rapier_direction(direction: Direction) -> Option<Vec3> {
    let value = Vec3::new(direction.x, direction.z, -direction.y);

    (value.length_squared() > f32::EPSILON).then(|| value.normalize())
}

/// Returns a positive finite radius value, or `None` otherwise.
fn positive_radius(radius: GameUnits) -> Option<f32> {
    let value = radius.value();

    (value.is_finite() && value > 0.0).then_some(value)
}

/// Maps a Rapier Y-up point back to the game frame.
pub(crate) fn from_rapier_point(point: Vec3) -> Position {
    Position::new(point.x, -point.z, point.y)
}

/// Maps game axis extents to Rapier axes.
fn to_rapier_extents(extents: Extents) -> Vec3 {
    Vec3::new(extents.x, extents.z, extents.y)
}
