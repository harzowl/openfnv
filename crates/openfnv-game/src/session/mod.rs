//! The walking session.

use std::f32::consts::{PI, TAU};

use openfnv_core::FormId;
use openfnv_data::{CELL_SIZE, Rotation, Transform, Vector3};
use openfnv_physics::{Character, CharacterConfig, PhysicsClock, PhysicsWorld};
use openfnv_save::State;
use openfnv_world::{CellHandle, FormHandle, World};

use crate::error::{Result, SessionError};

mod physics;
mod terrain;

pub use terrain::add_window_terrain;

/// The retail default for `fMouseSensitivity`.
pub const MOUSE_SENSITIVITY: f32 = 0.002;

/// The `MobileObject::SetLooking` pitch limit, 89 degrees in radians.
pub const LOOK_LIMIT: f32 = 1.553_343;

/// The retail sky's starting game hour.
pub const DEFAULT_GAME_HOUR: f32 = 10.0;

/// The retail `TimeScale` fallback, in game minutes per real minute.
pub const DEFAULT_TIME_SCALE: f32 = 30.0;

/// Door activation reach until the activation settings are read.
// TODO(#216): read fActivatePickLength and fActivatePickSphereRadius.
const ACTIVATE_RANGE: f32 = 160.0;

/// Downward acceleration in world units per second squared.
const GRAVITY: [f32; 3] = [0.0, 0.0, -800.0];

/// Temporary ground speed multiplier while sprinting.
// TODO(#239): remove with the retail console.
const SPRINT_MULTIPLIER: f32 = 2.0;

/// Input for one host frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Forward axis, positive is forward.
    pub forward: f32,

    /// Right axis, positive is right.
    pub right: f32,

    /// Set by input and consumed by the next fixed step.
    pub jump: bool,

    /// Look delta in radians for this frame.
    pub look: Rotation,

    /// Use request.
    pub activate: bool,

    /// Fly-mode toggle request.
    // TODO(#239): remove with the retail console.
    pub toggle_fly: bool,

    /// Vertical fly axis, positive up.
    // TODO(#239): remove with the retail console.
    pub vertical: f32,

    /// Temporary sprint request.
    // TODO(#239): remove with the retail console.
    pub sprint: bool,
}

/// A cell and player pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Cell holding the capsule; used for streaming and saves.
    pub cell: FormId,

    /// Capsule centre and rotation.
    pub transform: Transform,

    /// Eye offset above the capsule centre.
    pub eye_height: f32,
}

/// The world, physics, character and fixed step in one unit.
pub struct Session {
    /// Runtime world, shared with the scene builder.
    world: std::sync::Arc<World>,

    /// Owns bodies, colliders and the fixed-step integration state.
    physics: PhysicsWorld,

    /// Player capsule.
    character: Character,

    /// Cell containing the player; replaced on teleport.
    cell: CellHandle,

    /// Cached FormID used by save and door checks.
    cell_id: FormId,

    /// Worldspace containing the cell.
    worldspace: Option<FormHandle>,

    /// Fixed-step clock.
    clock: PhysicsClock,

    /// Temporary free-flight mode.
    // TODO(#239): remove with the retail console.
    flying: bool,

    /// Whether a prepared physics world is still on its way.
    physics_pending: bool,

    /// Player yaw and pitch in radians, shared with the camera.
    rotation: Rotation,

    /// A jump request latched until a fixed step consumes it.
    /// The original controller stores the request as a flag; latching it here
    /// keeps a press made on a frame with no fixed step.
    jump_requested: bool,

    /// Hour of day, clamped to `0..24` by the clock advance.
    game_hour: f32,

    /// Game hours per real second from `TimeScale`.
    hours_per_second: f32,
}

impl Session {
    /// Builds a session for one exterior cell.
    ///
    /// Errors when the cell is absent or lacks heights, a grid or an entry spawn.
    pub fn new(world: World, cell_id: FormId) -> Result<Self> {
        let cell = world
            .cell_by_id(cell_id)
            .ok_or(SessionError::MissingCell { cell: cell_id })?;
        let landscape = world
            .landscape(cell)
            .ok_or(SessionError::MissingLandscape { cell: cell_id })?;

        if landscape.heights.is_none() {
            return Err(SessionError::MissingLandscape { cell: cell_id });
        }

        world
            .cell(cell)
            .and_then(|cell| cell.grid())
            .ok_or(SessionError::MissingSpawn { cell: cell_id })?;

        let spawn = world
            .entry_spawn(cell)
            .ok_or(SessionError::MissingSpawn { cell: cell_id })?;
        let time_scale = world
            .global_by_editor_id("TimeScale")
            .map_or(DEFAULT_TIME_SCALE, |global| global.value);
        let worldspace = world.cell(cell).and_then(|cell| cell.worldspace());
        let mut physics = PhysicsWorld::new(GRAVITY);

        terrain::add_window_terrain(&mut physics, &world, cell);

        let config = CharacterConfig::default();
        let center = [
            spawn.transform.position.x,
            spawn.transform.position.y,
            spawn.transform.position.z + config.center_height(),
        ];
        let character = physics.add_character(center, config);

        Ok(Self {
            world: std::sync::Arc::new(world),
            physics,
            character,
            cell,
            cell_id,
            worldspace,
            clock: PhysicsClock::new(),
            flying: false,
            physics_pending: false,
            rotation: player_rotation(spawn.transform.rotation),
            jump_requested: false,
            game_hour: DEFAULT_GAME_HOUR,
            hours_per_second: time_scale / 3600.0,
        })
    }

    /// Advances the fixed step for one host frame.
    ///
    /// Look and the game clock advance every frame; movement and jumping run
    /// only on the clock's fixed steps. Fly mode skips the clock entirely.
    pub fn step(&mut self, input: Input, delta: f32) {
        self.apply_look(input.look);
        self.game_hour = (self.game_hour + delta * self.hours_per_second).rem_euclid(24.0);

        if input.toggle_fly {
            self.flying = !self.flying;
        }

        if self.flying {
            crate::fly::fly(
                &mut self.physics,
                &mut self.character,
                self.rotation,
                input,
                delta,
            );
            self.jump_requested = false;
            self.update_cell();

            return;
        }

        self.jump_requested |= input.jump;

        if self.physics_pending {
            self.update_cell();

            return;
        }

        let plan = self.clock.advance(delta);
        let speed_scale = if input.sprint { SPRINT_MULTIPLIER } else { 1.0 };

        for index in 0..plan.steps {
            let direction = self.direction(input);
            let jump = self.jump_requested && index == 0;

            self.physics.move_character(
                &mut self.character,
                direction,
                jump,
                speed_scale,
                plan.quantum,
            );
            self.physics.step(plan.quantum);
        }

        if plan.steps > 0 {
            self.jump_requested = false;
        }

        if input.activate {
            self.activate();
        }

        self.update_cell();
    }

    /// Activates the nearest load door in reach.
    ///
    /// Returns whether a door moved the player.
    pub fn activate(&mut self) -> bool {
        let _span = tracing::trace_span!("activate_door").entered();
        let Some(position) = self.physics.character_position(&self.character) else {
            return false;
        };
        let mut nearest: Option<(openfnv_data::Teleport, f32)> = None;

        for handle in self.world.references_in_window(self.cell, 0) {
            let Some(reference) = self.world.reference(handle) else {
                continue;
            };
            let Some(teleport) = reference.data().teleport else {
                continue;
            };
            let point = reference.data().transform.position;
            let distance = ((point.x - position[0]).powi(2)
                + (point.y - position[1]).powi(2)
                + (point.z - position[2]).powi(2))
            .sqrt();

            if distance <= ACTIVATE_RANGE && nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((teleport, distance));
            }
        }

        nearest.is_some_and(|(teleport, _)| self.teleport(teleport))
    }

    /// Moves the player through one load-door link.
    fn teleport(&mut self, teleport: openfnv_data::Teleport) -> bool {
        let _span = tracing::trace_span!("teleport_door", door = teleport.door.raw()).entered();
        tracing::info!(door = teleport.door.raw(), "using load door");

        let Some(destination) = self
            .world
            .form(teleport.door)
            .and_then(|form| self.world.reference_by_form(form))
            .and_then(|handle| self.world.reference(handle))
        else {
            return false;
        };
        let cell = destination.cell();
        let Some(form) = self
            .world
            .cell(cell)
            .and_then(|cell| self.world.form_data(cell.form()))
        else {
            return false;
        };
        let position = [
            teleport.transform.position.x,
            teleport.transform.position.y,
            teleport.transform.position.z + self.character.center_height(),
        ];

        self.physics
            .teleport_character(&mut self.character, position);
        self.cell = cell;
        self.cell_id = form.id();
        self.worldspace = self.world.cell(cell).and_then(|cell| cell.worldspace());
        self.rotation = player_rotation(teleport.transform.rotation);
        self.physics_pending = true;

        true
    }

    /// Rebuilds terrain and clears the static colliders for the current window.
    ///
    /// The host adds the new window's static colliders after this call. The
    /// character keeps its position and loses its velocity across the rebuild.
    pub fn reset_static_collision(&mut self) {
        let Some(position) = self.physics.character_position(&self.character) else {
            return;
        };

        self.physics = PhysicsWorld::new(GRAVITY);
        terrain::add_window_terrain(&mut self.physics, &self.world, self.cell);
        self.character = self
            .physics
            .add_character(position, CharacterConfig::default());
    }

    /// Moves the current cell to the grid square under the character.
    fn update_cell(&mut self) {
        let Some(worldspace) = self.worldspace else {
            return;
        };
        let Some(position) = self.physics.character_position(&self.character) else {
            return;
        };
        let x = (position[0] / CELL_SIZE).floor() as i32;
        let y = (position[1] / CELL_SIZE).floor() as i32;
        let Some(cell) = self.world.cell_in_grid(worldspace, x, y) else {
            return;
        };

        if cell == self.cell {
            return;
        }

        let Some(form) = self
            .world
            .cell(cell)
            .and_then(|cell| self.world.form_data(cell.form()))
        else {
            return;
        };

        self.cell = cell;
        self.cell_id = form.id();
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

    /// Returns the current cell and pose, including the eye offset.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        let position = self.physics.character_position(&self.character)?;

        Some(Pose {
            cell: self.cell_id,
            transform: Transform::new(Vector3::from_array(position), self.rotation),
            eye_height: self.character.eye_height(),
        })
    }

    /// Returns whether the temporary fly mode is active.
    #[must_use]
    pub const fn is_flying(&self) -> bool {
        self.flying
    }

    /// Hour used by the sky and weather; advanced by the session clock.
    #[must_use]
    pub const fn game_hour(&self) -> f32 {
        self.game_hour
    }

    /// Returns the current cell, which follows the player across the exterior grid.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Returns the runtime world as a read-only view.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Returns a handle that a background scene or collision builder can own.
    #[must_use]
    pub fn world_handle(&self) -> std::sync::Arc<World> {
        std::sync::Arc::clone(&self.world)
    }

    /// Writes a debug save.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let pose = self.pose().ok_or(SessionError::MissingPose)?;

        openfnv_save::write_state(
            path,
            State {
                cell: pose.cell,
                transform: pose.transform,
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
            .teleport_character(&mut self.character, state.transform.position.to_array());
        self.rotation = state.transform.rotation;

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

/// Converts a reference rotation to the player look basis.
///
/// Gamebryo reference yaw turns clockwise from +Y, while the player look basis
/// turns counter-clockwise. The reference pitch points down; the player look
/// pitch points up. Roll has no first-person look component.
fn player_rotation(rotation: Rotation) -> Rotation {
    Rotation::new(-rotation.pitch, 0.0, -rotation.yaw)
}

/// Wraps an angle to `[-pi, pi)`.
fn wrap_angle(angle: f32) -> f32 {
    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}
