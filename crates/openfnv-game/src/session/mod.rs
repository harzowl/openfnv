//! The walking session.

use std::f32::consts::{PI, TAU};

use openfnv_core::FormId;
use openfnv_data::{CELL_SIZE, Rotation, Transform, Vector3};
use openfnv_physics::{Character, CharacterConfig, PhysicsClock, PhysicsWorld};
use openfnv_world::{CellHandle, FormHandle, WeatherState, World};

use crate::error::{Result, SessionError};

mod activation;
mod physics;
mod save;
mod terrain;
mod water;
mod weather;

pub use terrain::add_window_terrain;

/// The retail default for `fMouseSensitivity`.
pub const MOUSE_SENSITIVITY: f32 = 0.002;

/// The `MobileObject::SetLooking` pitch limit, 89 degrees in radians.
pub const LOOK_LIMIT: f32 = 1.553_343;

/// The retail sky's starting game hour.
pub const DEFAULT_GAME_HOUR: f32 = 10.0;

/// The retail `TimeScale` fallback, in game minutes per real minute.
pub const DEFAULT_TIME_SCALE: f32 = 30.0;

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

    /// Capsule centre above the actor's feet.
    pub center_height: f32,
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

    /// Exterior cell window radius around the player cell.
    cell_radius: i32,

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

    /// Whole game days passed since the session started.
    days_passed: u32,

    /// Game hours per real second from `TimeScale`.
    hours_per_second: f32,

    /// Climate, region and forced weather selection with transition state.
    weather: WeatherState,
}

impl Session {
    /// Builds a session for one exterior cell and cell window radius.
    /// Errors when the cell is absent or lacks heights, a grid or an entry spawn.
    pub fn new(world: World, cell_id: FormId, cell_radius: i32) -> Result<Self> {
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
        let mut weather = WeatherState::new();
        weather.enter_cell(
            &world,
            cell,
            worldspace,
            spawn.transform.position.to_array(),
        );

        if let Some(mode) = weather::sky_mode(&world, cell, worldspace) {
            weather.update_mode(&world, mode, DEFAULT_GAME_HOUR);
        }

        let mut physics = PhysicsWorld::new(GRAVITY);

        terrain::add_window_terrain(&mut physics, &world, cell, cell_radius);

        let config = CharacterConfig::default();
        let center = [
            spawn.transform.position.x,
            spawn.transform.position.y,
            spawn.transform.position.z + config.center_height(),
        ];
        let character = physics.add_character(center, config);

        physics.refresh_queries();

        Ok(Self {
            world: std::sync::Arc::new(world),
            physics,
            character,
            cell,
            cell_id,
            worldspace,
            cell_radius,
            clock: PhysicsClock::new(),
            flying: false,
            physics_pending: false,
            rotation: player_rotation(spawn.transform.rotation),
            jump_requested: false,
            game_hour: DEFAULT_GAME_HOUR,
            days_passed: 0,
            hours_per_second: time_scale / 3600.0,
            weather,
        })
    }

    /// Advances the fixed step for one host frame.
    ///
    /// Look and the game clock advance every frame; movement and jumping run
    /// only on the clock's fixed steps. Fly mode skips the clock entirely.
    pub fn step(&mut self, input: Input, delta: f32) {
        self.apply_look(input.look);

        let advanced = self.game_hour + delta * self.hours_per_second;
        let days = (advanced / 24.0).floor();

        if days >= 1.0 {
            self.days_passed = self.days_passed.wrapping_add(days as u32);
        }

        self.game_hour = advanced.rem_euclid(24.0);
        self.decay_weather_flash(delta);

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
            self.update_weather();

            return;
        }

        self.jump_requested |= input.jump;

        if self.physics_pending {
            self.update_cell();
            self.update_weather();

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
        self.update_weather();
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
        self.weather.enter_cell(
            &self.world,
            cell,
            self.worldspace,
            teleport.transform.position.to_array(),
        );
        self.update_weather();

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
        terrain::add_window_terrain(&mut self.physics, &self.world, self.cell, self.cell_radius);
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
        self.weather
            .enter_cell(&self.world, cell, self.worldspace, position);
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

    /// Returns the current cell and pose, including the eye and centre offsets.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        let position = self.physics.character_position(&self.character)?;

        Some(Pose {
            cell: self.cell_id,
            transform: Transform::new(Vector3::from_array(position), self.rotation),
            eye_height: self.character.eye_height(),
            center_height: self.character.center_height(),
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

    /// Sets the hour of day, wrapping values outside `0..24`.
    pub fn set_game_hour(&mut self, hour: f32) {
        self.game_hour = hour.rem_euclid(24.0);
        self.update_weather();
    }

    /// Returns whole game days passed since the session started.
    #[must_use]
    pub const fn days_passed(&self) -> u32 {
        self.days_passed
    }

    /// Returns the current cell, which follows the player across the exterior grid.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Returns the exterior cell window radius used for terrain.
    #[must_use]
    pub const fn cell_radius(&self) -> i32 {
        self.cell_radius
    }

    /// Changes the exterior cell window radius for future terrain rebuilds.
    pub fn set_cell_radius(&mut self, cell_radius: i32) {
        self.cell_radius = cell_radius;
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
