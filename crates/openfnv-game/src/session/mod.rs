//! The walking session.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use openfnv_core::{Acceleration, Extents, FormId, GameTime, Position, Seconds};
use openfnv_data::{Rotation, Transform};
use openfnv_loader::{DeferredCellWorker, DeferredCells};
use openfnv_physics::{Character, CharacterConfig, PhysicsClock, PhysicsWorld};
use openfnv_world::{CellHandle, FormHandle, WeatherState, World};

use openfnv_obscript::ScriptRuntime;

use crate::error::{Result, SessionError};

pub use access::mouse_look;
use access::player_rotation;
use character::character_config;

mod access;
mod activation;
mod actors;
mod cells;
mod character;
mod fly;
mod inventory;
mod physics;
mod save;
mod save_inventory;
mod script;
mod terrain;
mod water;
mod weather;

pub use terrain::{
    TerrainAddStats, TerrainCellSnapshot, TerrainWindowSnapshot, add_window_terrain,
    add_window_terrain_snapshot, snapshot_window_terrain,
};

/// The retail default for `fMouseSensitivity`.
const MOUSE_SENSITIVITY: f32 = 0.002;

/// The `MobileObject::SetLooking` pitch limit, 89 degrees in radians.
const LOOK_LIMIT: f32 = 1.553_343;

/// The retail sky's starting game hour.
const DEFAULT_GAME_HOUR: f32 = 10.0;

/// The retail `TimeScale` fallback, in game minutes per real minute.
const DEFAULT_TIME_SCALE: f32 = 30.0;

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

    /// Background deferred cell payload loader, when startup used lazy loading.
    cells: Option<DeferredCellWorker>,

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

    /// Global script time multiplier applied to simulation and scripts.
    global_time_multiplier: f32,

    /// Whether audio playback ignores the global time multiplier.
    // TODO(#418): pass this flag to an audio backend once one exists.
    audio_ignore_time_multiplier: bool,

    /// Climate, region and forced weather selection with transition state.
    weather: WeatherState,

    /// Imposter reference forms listed by the current cell's active regions.
    active_imposters: HashSet<FormId>,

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
        cells.preload_spawn_references(&mut world, cell)?;

        let shared = Arc::new(RwLock::new(world));
        let worker = DeferredCellWorker::start(Arc::clone(&shared), cells)
            .map_err(|source| SessionError::CellWorker { source })?;

        Self::build(shared, Some(worker), cell_id, cell_radius, half_extents)
    }

    /// Builds session state from a shared runtime world.
    fn build(
        shared: Arc<RwLock<World>>,
        cells: Option<DeferredCellWorker>,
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

        let config = character_config(
            world,
            half_extents.unwrap_or(CharacterConfig::fallback_half_extents()),
            1.0,
        );
        let terrain = terrain::snapshot_window_terrain(world, cell, cell_radius);
        let script = ScriptRuntime::new(world);
        drop(guard);

        let gravity = Acceleration::new(0.0, 0.0, config.gravity);
        let mut physics = PhysicsWorld::new(gravity);
        let terrain_stats = terrain::add_window_terrain_snapshot(&mut physics, &terrain);

        if terrain_stats.rejected > 0 {
            tracing::warn!(
                rejected = terrain_stats.rejected,
                "terrain colliders rejected"
            );
        }

        let center = Position::new(
            spawn.transform.position.x,
            spawn.transform.position.y,
            spawn.transform.position.z + config.center_height(),
        );

        let character = physics.add_character(center, config);

        physics.refresh_queries();

        let mut session = Self {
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
            global_time_multiplier: 1.0,
            audio_ignore_time_multiplier: false,
            weather,
            active_imposters: HashSet::new(),
            script,
            plugins: vec!["FalloutNV.esm".to_string()],
            play_time_seconds: 0.0,
        };
        session.enter_imposter_cell(cell, spawn_position);

        Ok(session)
    }

    /// Locks the shared world for reading, recovering after a worker panic.
    pub(super) fn read_world(&self) -> RwLockReadGuard<'_, World> {
        self.world.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Requests deferred payload materialisation for the current window.
    ///
    /// Decoding and world application run on the named deferred-cell worker;
    /// the frame thread only queues the request and polls completed work.
    fn ensure_window(&mut self, center: CellHandle) -> Result<()> {
        if let Some(cells) = self.cells.as_mut() {
            cells.request_window(center, self.cell_radius);
        }

        Ok(())
    }

    /// Polls completed deferred-cell work and logs worker failures.
    fn poll_deferred(&mut self) {
        let Some(cells) = self.cells.as_mut() else {
            return;
        };

        while let Some(result) = cells.poll() {
            if let Err(error) = result {
                tracing::warn!(%error, "deferred cell window load failed");
            }
        }
    }

    /// Returns whether deferred cells still have unloaded records.
    #[must_use]
    pub fn pending_cell_records(&self) -> usize {
        self.cells
            .as_ref()
            .map_or(0, DeferredCellWorker::pending_records)
    }

    /// Returns loader counts accumulated by materialised cell payloads.
    #[must_use]
    pub fn loaded_cell_stats(&self) -> openfnv_loader::LoadStats {
        self.cells
            .as_ref()
            .map_or_else(Default::default, DeferredCellWorker::stats)
    }

    /// Returns how many cells have had deferred payload materialised.
    #[must_use]
    pub fn loaded_cell_count(&self) -> usize {
        self.cells
            .as_ref()
            .map_or(0, DeferredCellWorker::loaded_cell_count)
    }

    /// Returns the deferred payload revision used to invalidate worker windows.
    #[must_use]
    pub fn cell_payload_revision(&self) -> u64 {
        self.cells.as_ref().map_or(0, DeferredCellWorker::revision)
    }

    /// Returns whether a deferred cell window is still being materialised.
    #[must_use]
    pub fn cell_window_pending(&self) -> bool {
        self.cells
            .as_ref()
            .is_some_and(DeferredCellWorker::is_window_pending)
    }

    /// Advances the fixed step for one host frame.
    ///
    /// Look and the game clock advance every frame; movement and jumping run
    /// only on the clock's fixed steps. Fly mode skips the clock entirely.
    pub fn step(&mut self, input: Input, delta: Seconds) {
        self.poll_deferred();
        self.apply_look(input.look);

        let elapsed = delta.value();
        let scaled_elapsed = elapsed * self.simulation_time_multiplier();

        if elapsed.is_finite() && elapsed > 0.0 {
            self.play_time_seconds += f64::from(elapsed);
        }

        let advanced = self.game_hour + scaled_elapsed * self.hours_per_second;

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
                scaled_elapsed,
            );
            self.jump_requested = false;
            self.update_cell();
            self.update_weather();
            self.update_scripts(Seconds::new(scaled_elapsed));

            return;
        }

        self.jump_requested |= input.jump;
        self.update_swimming();

        if self.physics_pending {
            self.update_cell();
            self.update_weather();
            self.update_scripts(Seconds::new(scaled_elapsed));

            return;
        }

        let plan = self.clock.advance(Seconds::new(scaled_elapsed));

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
        self.update_scripts(Seconds::new(scaled_elapsed));
    }

    /// Returns the non-negative time multiplier used for simulation steps.
    fn simulation_time_multiplier(&self) -> f32 {
        if self.global_time_multiplier.is_finite() {
            self.global_time_multiplier.max(0.0)
        } else {
            0.0
        }
    }
}
