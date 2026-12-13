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

/// A simple Rapier world.
pub struct PhysicsWorld {
    /// Gravity vector.
    gravity: Vector,

    /// Integration parameters.
    integration: IntegrationParameters,

    /// The physics pipeline.
    pipeline: PhysicsPipeline,

    /// Island manager.
    islands: IslandManager,

    /// Broad phase.
    broad_phase: BroadPhaseBvh,

    /// Narrow phase.
    narrow_phase: NarrowPhase,

    /// Rigid bodies.
    bodies: RigidBodySet,

    /// Colliders.
    colliders: ColliderSet,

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
            gravity: Vec3::new(gravity[0], gravity[1], gravity[2]),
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
        let body = self.bodies.insert(
            builder
                .translation(Vec3::new(position[0], position[1], position[2]))
                .build(),
        );
        let collider =
            ColliderBuilder::cuboid(half_extents[0], half_extents[1], half_extents[2]).build();

        self.colliders
            .insert_with_parent(collider, body, &mut self.bodies);

        let index = self.handles.len();
        self.handles.push(body);

        BodyHandle { index }
    }

    /// Returns one body's translation.
    #[must_use]
    pub fn body_position(&self, handle: BodyHandle) -> Option<[f32; 3]> {
        let body = self.handles.get(handle.index)?;
        let position = self.bodies.get(*body)?.translation();

        Some([position.x, position.y, position.z])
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
