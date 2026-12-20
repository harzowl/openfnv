//! The walking session.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use openfnv_core::{Extents, FormId, Seconds};
use openfnv_data::Rotation;
use openfnv_loader::{DeferredCellWorker, DeferredCells};
use openfnv_physics::{Character, PhysicsClock, PhysicsWorld};
use openfnv_world::{CellHandle, FormHandle, WeatherState, World};

use openfnv_obscript::{DisabledControls, ScriptAction, ScriptRuntime};

use crate::character::CharacterSheet;

use crate::error::{Result, SessionError};
pub use ai::FurnitureMarker;
pub use dialogue::{
    DialogueCameraView, DialogueFocusTarget, DialogueLineView, DialogueTopicChoice,
    DialogueVoiceAsset, LipError, LipSync, LipWeights, PhonemeChannel,
};
pub use input::{Input, Pose};
pub use opening_ui::{
    AppearanceModal, MessageModal, NameModal, OpeningModal, SpecialModal, TagsModal, TraitsModal,
    eye_color_label, face_preset_label, hair_style_label, race_label, sex_label, skin_tone_label,
    special_attribute, special_label,
};

mod ai;
mod ai_state;
mod build;
mod character;
mod conditions;
mod dialogue;
mod input;
mod inventory;
mod opening;
mod opening_controls;
mod opening_creation;
pub(crate) mod opening_text;
mod opening_ui;
mod player;
mod save;
mod world;

pub use player::{MouseMotion, mouse_look};
use player::{character_config, player_rotation};
use world::terrain;
pub use world::terrain::{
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

    /// Fixed-step character controllers for moving placed actors.
    actor_characters: std::collections::BTreeMap<FormId, Character>,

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

    /// Player identity, character creation and progression state.
    character_sheet: CharacterSheet,

    /// Player scale requested by scripts; starts at one.
    player_scale: f32,

    /// Script actions waiting for the host to consume.
    script_actions: Vec<ScriptAction>,

    /// Opening dialogue state.
    dialogue: dialogue::DialogueState,

    /// Opening modal UI state.
    opening_ui: opening_ui::OpeningUi,

    /// Previously occupied opening trigger volumes.
    opening_triggers: HashSet<FormId>,

    /// Whether the opening trigger volumes are active.
    opening_started: bool,

    /// Whether the exit conversation has been started.
    exit_conversation_started: bool,

    /// AI package selection, movement and active idle state.
    ai: ai::AiState,

    /// Furniture model markers keyed by furniture base form.
    furniture_markers: std::collections::BTreeMap<FormId, Vec<FurnitureMarker>>,
}

/// Acquires write access to the shared session world.
pub(crate) fn lock_world(world: &RwLock<World>) -> RwLockWriteGuard<'_, World> {
    world.write().unwrap_or_else(PoisonError::into_inner)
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

        if self.opening_ui.modal.is_some() {
            return;
        }

        let dialogue_open = self.dialogue.active.is_some() || !self.dialogue.topics.is_empty();
        let controls = self.script.player_controls();
        let input = if dialogue_open {
            Input::default()
        } else {
            gate_input(input, controls)
        };

        if !controls.looking && !dialogue_open {
            self.apply_look(input.look);
        }

        self.update_dialogue_camera(delta);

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
            player::fly::fly(
                &mut self.physics,
                &mut self.character,
                self.rotation,
                input,
                scaled_elapsed,
            );
            self.jump_requested = false;
            self.update_cell();
            self.finish_skipped_step(scaled_elapsed);

            return;
        }

        self.jump_requested |= input.jump;
        self.update_swimming();

        if self.physics_pending {
            self.finish_skipped_step(scaled_elapsed);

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
            self.update_ai_packages(plan.quantum);
            self.physics.step(plan.quantum);
        }

        if plan.steps > 0 {
            self.jump_requested = false;
        } else {
            self.update_ai_packages(Seconds::new(0.0));
        }

        if input.activate {
            self.activate();
        }

        self.update_cell();
        self.update_weather();
        self.update_scripts(Seconds::new(scaled_elapsed));
    }

    /// Advances world and script state when fixed movement steps are skipped.
    fn finish_skipped_step(&mut self, scaled_elapsed: f32) {
        self.update_cell();
        self.update_weather();
        self.update_scripts(Seconds::new(scaled_elapsed));
        self.update_ai_packages(Seconds::new(0.0));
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

/// Applies disabled player-control categories to one frame of input.
///
/// Movement also gates object activation, matching the retail flag. Fighting
/// only gates weapon use, so it does not block activating world objects.
pub(crate) fn gate_input(mut input: Input, controls: DisabledControls) -> Input {
    if controls.looking {
        input.look = Rotation::default();
    }

    if controls.movement {
        input.forward = 0.0;
        input.right = 0.0;
        input.jump = false;
        input.vertical = 0.0;
        input.activate = false;
    }

    input
}
