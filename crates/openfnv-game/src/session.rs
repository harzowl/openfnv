//! The walking session.

use std::f32::consts::{PI, TAU};

use openfnv_core::FormId;
use openfnv_data::Rotation;
use openfnv_physics::{Character, CharacterConfig, PhysicsClock, PhysicsWorld};
use openfnv_save::State;
use openfnv_world::{CellHandle, World};

use crate::error::{Result, SessionError};

/// The retail default for `fMouseSensitivity`.
pub const MOUSE_SENSITIVITY: f32 = 0.002;

/// The `MobileObject::SetLooking` pitch limit, 89 degrees in radians.
pub const LOOK_LIMIT: f32 = 1.553_343;

/// Input for one host frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Forward axis, positive is forward.
    pub forward: f32,

    /// Right axis, positive is right.
    pub right: f32,

    /// Jump request.
    pub jump: bool,

    /// Look delta in radians for this frame.
    pub look: Rotation,
}

/// A cell and player pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The cell FormID.
    pub cell: FormId,

    /// Capsule centre in world units.
    pub position: [f32; 3],

    /// Euler rotation in radians.
    pub rotation: Rotation,
}

/// The world, physics, character and fixed step in one unit.
pub struct Session {
    /// Runtime world.
    world: World,

    /// Physics world.
    physics: PhysicsWorld,

    /// Player capsule.
    character: Character,

    /// Current cell.
    cell: CellHandle,

    /// Current cell FormID.
    cell_id: FormId,

    /// Fixed-step clock.
    clock: PhysicsClock,

    /// Player rotation.
    rotation: Rotation,

    /// A jump request latched until a fixed step consumes it.
    ///
    /// The original controller stores the request as a flag; latching it here
    /// keeps a press made on a frame with no fixed step.
    jump_requested: bool,
}

impl Session {
    /// Builds a session for one exterior cell.
    pub fn new(world: World, cell_id: FormId) -> Result<Self> {
        let cell = world
            .cell_by_id(cell_id)
            .ok_or(SessionError::MissingCell { cell: cell_id })?;
        let landscape = world
            .landscape(cell)
            .ok_or(SessionError::MissingLandscape { cell: cell_id })?;
        let heights = landscape
            .heights
            .as_ref()
            .ok_or(SessionError::MissingLandscape { cell: cell_id })?;
        let grid = world
            .cell(cell)
            .and_then(|cell| cell.grid())
            .ok_or(SessionError::MissingSpawn { cell: cell_id })?;
        let spawn = world
            .entry_spawn(cell)
            .ok_or(SessionError::MissingSpawn { cell: cell_id })?;
        let mut physics = PhysicsWorld::new([0.0, 0.0, -800.0]);

        let _ = physics.add_terrain(grid.x, grid.y, heights);

        let character = physics.add_character(
            [spawn.position.x, spawn.position.y, spawn.position.z + 64.0],
            CharacterConfig::default(),
        );

        Ok(Self {
            world,
            physics,
            character,
            cell,
            cell_id,
            clock: PhysicsClock::new(),
            rotation: spawn.rotation,
            jump_requested: false,
        })
    }

    /// Advances the fixed step for one host frame.
    pub fn step(&mut self, input: Input, delta: f32) {
        self.apply_look(input.look);
        self.jump_requested |= input.jump;

        let plan = self.clock.advance(delta);

        for index in 0..plan.steps {
            let direction = self.direction(input);
            let jump = self.jump_requested && index == 0;

            self.physics
                .move_character(&mut self.character, direction, jump, plan.quantum);
            self.physics.step(plan.quantum);
        }

        if plan.steps > 0 {
            self.jump_requested = false;
        }
    }

    /// Adds one world-space convex hull as static collision.
    ///
    /// Returns whether Rapier accepted the hull.
    pub fn add_static_hull(&mut self, vertices: &[[f32; 3]]) -> bool {
        self.physics.add_static_convex_hull(vertices).is_some()
    }

    /// Adds one world-space triangle mesh as static collision.
    ///
    /// Returns whether Rapier accepted the mesh.
    pub fn add_static_trimesh(&mut self, vertices: &[[f32; 3]], triangles: &[[u32; 3]]) -> bool {
        self.physics
            .add_static_trimesh(vertices, triangles)
            .is_some()
    }

    /// Returns the current cell and pose.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        Some(Pose {
            cell: self.cell_id,
            position: self.physics.character_position(&self.character)?,
            rotation: self.rotation,
        })
    }

    /// Returns the current cell.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Returns the runtime world.
    #[must_use]
    pub const fn world(&self) -> &World {
        &self.world
    }

    /// Writes a debug save.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let pose = self.pose().ok_or(SessionError::MissingPose)?;

        openfnv_save::write_state(
            path,
            State {
                cell: pose.cell,
                position: pose.position,
                rotation: pose.rotation,
            },
        )?;

        Ok(())
    }

    /// Restores a debug save that belongs to this cell.
    pub fn load(&mut self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let state = openfnv_save::read_state(path)?;

        if state.cell != self.cell_id {
            return Err(SessionError::WrongCell {
                saved: state.cell,
                current: self.cell_id,
            });
        }

        self.physics
            .teleport_character(&mut self.character, state.position);
        self.rotation = state.rotation;

        Ok(())
    }

    /// Applies a mouse-look delta to the player rotation.
    ///
    /// `MobileObject::SetLooking` clamps the looking angle and the heading
    /// wraps to `[-pi, pi)`. The look is per host frame, so it lands even when
    /// the clock returns no fixed step.
    fn apply_look(&mut self, look: Rotation) {
        self.rotation.yaw = wrap_angle(self.rotation.yaw + look.yaw);
        self.rotation.pitch = (self.rotation.pitch + look.pitch).clamp(-LOOK_LIMIT, LOOK_LIMIT);
    }

    /// Maps the axes to a world-space horizontal direction.
    fn direction(&self, input: Input) -> [f32; 2] {
        let (sine, cosine) = self.rotation.yaw.sin_cos();
        let forward = [-sine, cosine];
        let right = [cosine, sine];

        [
            forward[0] * input.forward + right[0] * input.right,
            forward[1] * input.forward + right[1] * input.right,
        ]
    }
}

/// Wraps an angle to `[-pi, pi)`.
fn wrap_angle(angle: f32) -> f32 {
    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}
