//! The walking session.

use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use openfnv_core::{
    Acceleration, Extents, FormId, GameTime, GameUnits, GameUnitsPerSecond, Position, Seconds,
};
use openfnv_data::{Rotation, Transform};
use openfnv_loader::DeferredCells;
use openfnv_physics::{
    Character, CharacterConfig, DEFAULT_HALF_EXTENTS, GRAVITY, PhysicsClock, PhysicsWorld,
};
use openfnv_world::{CellHandle, FormHandle, WeatherState, World};

use openfnv_obscript::ScriptRuntime;

use crate::error::{Result, SessionError};

use access::player_rotation;

mod access;
mod activation;
mod cells;
mod fly;
mod physics;
mod save;
mod script;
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
const WORLD_GRAVITY: Acceleration = Acceleration::new(0.0, 0.0, -GRAVITY);

/// Fallback ground speed before loaded GMST values override it.
///
/// `fMoveBaseSpeed` is 77 and `fMoveRunMult` 4 in `FalloutNV.esm`.
const DEFAULT_MOVE_BASE_SPEED: f32 = 77.0;

/// Fallback run multiplier before loaded GMST values override it.
const DEFAULT_MOVE_RUN_MULTIPLIER: f32 = 4.0;

/// Fallback minimum jump height before loaded GMST values override it.
const DEFAULT_JUMP_HEIGHT: f32 = 64.0;

/// Fallback swimming jump-height multiplier before loaded GMST values override it.
const DEFAULT_JUMP_SWIMMING_MULTIPLIER: f32 = 2.0;

/// Player actor-value SpeedMult before equipment and condition modifiers.
const DEFAULT_SPEED_MULTIPLIER: f32 = 100.0;

/// Water depth share of actor height that enters the swimming controller state.
const SWIMMING_DEPTH_THRESHOLD: f32 = 0.7;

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
    /// Runtime world, shared with the scene and collision builders.
    world: Arc<RwLock<World>>,

    /// Deferred cell payload source, when startup used lazy cell loading.
    cells: Option<DeferredCells>,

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
    ///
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

    /// ObScript quest instances, locals and dynamic reference state.
    script: ScriptRuntime,

    /// Plugin names recorded in saves written by this session.
    plugins: Vec<String>,

    /// Total real play time for the save header, in seconds.
    play_time_seconds: f64,
}

impl Session {
    /// Builds a session for one exterior cell and cell window radius.
    ///
    /// Errors when the cell is absent or lacks heights, a grid or an entry spawn.
    pub fn new(world: World, cell_id: FormId, cell_radius: i32) -> Result<Self> {
        Self::new_with_bound(world, cell_id, cell_radius, None)
    }

    /// Builds a session using the player skeleton's `BSBound` half extents.
    ///
    /// `None` keeps the engine's fallback humanoid extents. Move speed, jump
    /// height and gravity come from the loaded world's game settings.
    pub fn new_with_bound(
        world: World,
        cell_id: FormId,
        cell_radius: i32,
        half_extents: Option<Extents>,
    ) -> Result<Self> {
        let shared = Arc::new(RwLock::new(world));

        Self::build(shared, None, cell_id, cell_radius, half_extents)
    }

    /// Builds a session over an eagerly indexed world with deferred cell payloads.
    ///
    /// The initial cell window is materialised before the session starts; later
    /// cell transitions load only cells entering the window.
    pub fn new_with_cells(
        mut world: World,
        mut cells: DeferredCells,
        cell_id: FormId,
        cell_radius: i32,
        half_extents: Option<Extents>,
    ) -> Result<Self> {
        cells.preload_script_references(&mut world)?;

        let cell = world
            .cell_by_id(cell_id)
            .ok_or(SessionError::MissingCell { cell: cell_id })?;

        cells.ensure_window(&mut world, cell, cell_radius)?;

        let shared = Arc::new(RwLock::new(world));

        Self::build(shared, Some(cells), cell_id, cell_radius, half_extents)
    }

    /// Builds session state from a shared runtime world.
    fn build(
        shared: Arc<RwLock<World>>,
        cells: Option<DeferredCells>,
        cell_id: FormId,
        cell_radius: i32,
        half_extents: Option<Extents>,
    ) -> Result<Self> {
        let guard = shared.read().unwrap_or_else(PoisonError::into_inner);
        let world = &*guard;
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

        let spawn_position = spawn.transform.position;
        weather.enter_cell(world, cell, worldspace, spawn_position);

        if let Some(mode) = weather::sky_mode(world, cell, worldspace) {
            weather.update_mode(world, mode, GameTime::from_hours(DEFAULT_GAME_HOUR));
        }

        let mut physics = PhysicsWorld::new(WORLD_GRAVITY);

        terrain::add_window_terrain(&mut physics, world, cell, cell_radius);

        let config = character_config(world, half_extents.unwrap_or(DEFAULT_HALF_EXTENTS), 1.0);

        let center = Position::new(
            spawn.transform.position.x,
            spawn.transform.position.y,
            spawn.transform.position.z + config.center_height(),
        );

        let character = physics.add_character(center, config);

        physics.refresh_queries();

        let script = ScriptRuntime::new(world);
        drop(guard);

        Ok(Self {
            world: shared,
            cells,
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
            script,
            plugins: vec!["FalloutNV.esm".to_string()],
            play_time_seconds: 0.0,
        })
    }

    /// Locks the shared world for reading, recovering after a worker panic.
    pub(super) fn read_world(&self) -> RwLockReadGuard<'_, World> {
        self.world.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Materialises deferred payload for every cell in the current window.
    fn ensure_window(&mut self, center: CellHandle) -> Result<()> {
        if self.cells.is_none() {
            return Ok(());
        }

        let radius = self.cell_radius;
        let _span = tracing::trace_span!("load_cell_window", radius).entered();
        let mut world = self.world.write().unwrap_or_else(PoisonError::into_inner);
        let Some(cells) = self.cells.as_mut() else {
            return Ok(());
        };
        cells.ensure_window(&mut world, center, radius)?;

        Ok(())
    }

    /// Returns whether deferred cells still have unloaded records.
    #[must_use]
    pub fn pending_cell_records(&self) -> usize {
        self.cells
            .as_ref()
            .map_or(0, DeferredCells::pending_records)
    }

    /// Returns loader counts accumulated by materialised cell payloads.
    #[must_use]
    pub fn loaded_cell_stats(&self) -> openfnv_loader::LoadStats {
        self.cells
            .as_ref()
            .map_or_else(Default::default, DeferredCells::stats)
    }

    /// Returns how many cells have had deferred payload materialised.
    #[must_use]
    pub fn loaded_cell_count(&self) -> usize {
        self.cells
            .as_ref()
            .map_or(0, DeferredCells::loaded_cell_count)
    }

    /// Advances the fixed step for one host frame.
    ///
    /// Look and the game clock advance every frame; movement and jumping run
    /// only on the clock's fixed steps. Fly mode skips the clock entirely.
    pub fn step(&mut self, input: Input, delta: Seconds) {
        self.apply_look(input.look);

        let elapsed = delta.value();

        if elapsed.is_finite() && elapsed > 0.0 {
            self.play_time_seconds += f64::from(elapsed);
        }

        let advanced = self.game_hour + elapsed * self.hours_per_second;

        let days = (advanced / 24.0).floor();

        if days >= 1.0 {
            self.days_passed = self.days_passed.wrapping_add(days as u32);
        }

        self.game_hour = advanced.rem_euclid(24.0);
        self.decay_weather_flash(delta);

        if self.flying {
            self::fly::fly(
                &mut self.physics,
                &mut self.character,
                self.rotation,
                input,
                elapsed,
            );
            self.jump_requested = false;
            self.update_cell();
            self.update_weather();
            self.update_scripts(delta);

            return;
        }

        self.jump_requested |= input.jump;
        self.update_swimming();

        if self.physics_pending {
            self.update_cell();
            self.update_weather();
            self.update_scripts(delta);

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
        self.update_scripts(delta);
    }
}

/// Builds the player's character tuning from loaded settings and skeleton bounds.
pub(crate) fn character_config(
    world: &World,
    half_extents: Extents,
    actor_scale: f32,
) -> CharacterConfig {
    let move_speed = move_speed_for(world, DEFAULT_SPEED_MULTIPLIER);
    let jump_height = game_setting_float(world, "fJumpHeightMin", DEFAULT_JUMP_HEIGHT);
    let swimming_multiplier =
        game_setting_float(world, "fJumpSwimmingMult", DEFAULT_JUMP_SWIMMING_MULTIPLIER);

    CharacterConfig::from_half_extents(
        half_extents,
        actor_scale,
        GameUnitsPerSecond::new(move_speed),
        GameUnits::new(jump_height),
        swimming_multiplier,
    )
}

/// Returns a finite float game setting or its documented fallback.
fn game_setting_float(world: &World, name: &str, fallback: f32) -> f32 {
    world
        .game_setting_float(name)
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
}

/// Computes ground speed from the loaded GMST values and a SpeedMult value.
pub(super) fn move_speed_for(world: &World, speed_multiplier: f32) -> f32 {
    let base_speed = game_setting_float(world, "fMoveBaseSpeed", DEFAULT_MOVE_BASE_SPEED);
    let run_multiplier = game_setting_float(world, "fMoveRunMult", DEFAULT_MOVE_RUN_MULTIPLIER);

    base_speed * speed_multiplier * 0.01 * run_multiplier
}

impl Session {
    /// Updates the controller's swimming state from the active cell's water depth.
    fn update_swimming(&mut self) {
        let Some(water) = self.water_height() else {
            self.character.set_swimming(false);

            return;
        };

        let Some(position) = self.physics.character_position(&self.character) else {
            self.character.set_swimming(false);

            return;
        };

        let config = *self.character.config();

        let feet = position.z - config.center_height();

        let actor_height = config.actor_height().max(f32::EPSILON);

        let depth = (water - feet) / actor_height;
        self.character
            .set_swimming(depth >= SWIMMING_DEPTH_THRESHOLD);
    }
}
