//! A Rapier world behind project handles.

use rapier3d::prelude::*;

/// A handle to one body in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyHandle {
    /// Index into the world's handle list.
    index: usize,
}

impl BodyHandle {
    /// Returns the internal index.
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

    /// Integration parameters.
    integration: IntegrationParameters,

    /// The physics pipeline.
    pipeline: PhysicsPipeline,

    /// Island manager.
    islands: IslandManager,

    /// Broad phase.
    pub(crate) broad_phase: BroadPhaseBvh,

    /// Narrow phase.
    pub(crate) narrow_phase: NarrowPhase,

    /// Rigid bodies.
    pub(crate) bodies: RigidBodySet,

    /// Colliders.
    pub(crate) colliders: ColliderSet,

    /// Impulse joints.
    impulse_joints: ImpulseJointSet,

    /// Multibody joints.
    multibody_joints: MultibodyJointSet,

    /// Soft bodies.
    soft_bodies: SoftBodySet,

    /// CCD solver.
    ccd: CCDSolver,

    /// Rapier handles in creation order.
    handles: Vec<RigidBodyHandle>,
}

impl PhysicsWorld {
    /// Creates an empty world with the given gravity.
    #[must_use]
    pub fn new(gravity: [f32; 3]) -> Self {
        Self {
            gravity: to_rapier_point(gravity),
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
        }
    }

    /// Adds a fixed box.
    pub fn add_static_box(&mut self, position: [f32; 3], half_extents: [f32; 3]) -> BodyHandle {
        self.add_box(position, half_extents, None)
    }

    /// Adds a dynamic box with a density.
    pub fn add_dynamic_box(
        &mut self,
        position: [f32; 3],
        half_extents: [f32; 3],
        density: f32,
    ) -> BodyHandle {
        self.add_box(position, half_extents, Some(density))
    }

    /// Adds one box body.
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
    /// Returns `None` when Rapier cannot form a hull from the points.
    pub fn add_static_convex_hull(&mut self, vertices: &[[f32; 3]]) -> Option<BodyHandle> {
        let points = rapier_points(vertices);
        let shape = ColliderBuilder::convex_hull(&points)?;

        Some(self.add_fixed_shape(shape))
    }

    /// Adds a fixed triangle mesh from world-space game vertices.
    ///
    /// Returns `None` when Rapier rejects the mesh.
    pub fn add_static_trimesh(
        &mut self,
        vertices: &[[f32; 3]],
        triangles: &[[u32; 3]],
    ) -> Option<BodyHandle> {
        let points = rapier_points(vertices);
        let shape = ColliderBuilder::trimesh(points, triangles.to_vec()).ok()?;

        Some(self.add_fixed_shape(shape))
    }

    /// Returns one body's translation.
    #[must_use]
    pub fn body_position(&self, handle: BodyHandle) -> Option<[f32; 3]> {
        let body = self.handles.get(handle.index)?;
        let position = self.bodies.get(*body)?.translation();

        Some(from_rapier_point(position))
    }

    /// Adds a fixed body with one prepared collider.
    pub(crate) fn add_fixed_shape(&mut self, shape: ColliderBuilder) -> BodyHandle {
        let body = self.bodies.insert(RigidBodyBuilder::fixed().build());

        self.colliders
            .insert_with_parent(shape.build(), body, &mut self.bodies);

        let index = self.handles.len();
        self.handles.push(body);

        BodyHandle { index }
    }

    /// Returns the number of bodies.
    #[must_use]
    pub fn body_count(&self) -> usize {
        self.handles.len()
    }

    /// Advances the world by one fixed step.
    pub fn step(&mut self, quantum: f32) {
        self.integration.dt = quantum;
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

/// Maps game vertices to Rapier points.
fn rapier_points(vertices: &[[f32; 3]]) -> Vec<Vec3> {
    vertices
        .iter()
        .map(|point| to_rapier_point(*point))
        .collect()
}

/// Maps a game Z-up point to Rapier's Y-up frame.
pub(crate) fn to_rapier_point(point: [f32; 3]) -> Vec3 {
    Vec3::new(point[0], point[2], -point[1])
}

/// Maps a Rapier Y-up point back to the game frame.
pub(crate) fn from_rapier_point(point: Vec3) -> [f32; 3] {
    [point.x, -point.z, point.y]
}

/// Maps game axis extents to Rapier axes.
fn to_rapier_extents(extents: [f32; 3]) -> [f32; 3] {
    [extents[0], extents[2], extents[1]]
}
