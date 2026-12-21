//! The walking session.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use openfnv_core::{Extents, FormId, Seconds};
use openfnv_data::Rotation;
use openfnv_loader::{DeferredCellWorker, DeferredCells};
use openfnv_physics::{CharacterConfig, PhysicsWorld};
use openfnv_world::{CellHandle, WeatherState, World};

use openfnv_obscript::{DisabledControls, ScriptAction, ScriptRuntime};

use crate::character::CharacterSheet;

use crate::error::{Result, SessionError};
pub use dialogue::{
    DialogueCameraView, DialogueLineView, DialogueTopicChoice, DialogueVoiceAsset, LipError,
    LipSync, LipWeights, PhonemeChannel,
};
pub use input::{Input, InputControls, Pose};
pub use opening_ui::{
    AppearanceModal, MessageModal, NameModal, OpeningModal, SpecialModal, TagsModal, TraitsModal,
    eye_color_label, face_preset_label, hair_style_label, race_label, sex_label, skin_tone_label,
    special_attribute, special_label,
};

mod build;
mod character;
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
mod time;
mod world;

pub use player::MouseMotion;
use player::{PlayerState, character_config, player_rotation};
use time::SessionTime;
use world::terrain;
pub use world::terrain::{TerrainAddStats, TerrainCellSnapshot, TerrainWindowSnapshot};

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

/// Shared world handle, deferred cell loader, cell window and active imposters.
pub(crate) struct SessionWorld {
    /// Runtime world, shared with the scene and collision builders.
    pub(crate) world: Arc<RwLock<World>>,

    /// Background deferred cell payload loader, when startup used lazy loading.
    pub(crate) cells: Option<DeferredCellWorker>,

    /// Exterior cell window radius around the player cell.
    pub(crate) cell_radius: i32,

    /// Imposter reference forms listed by the current cell's active regions.
    pub(crate) active_imposters: HashSet<FormId>,
}

/// Runtime player scale and opening conversation progress flags.
pub(crate) struct SessionFlags {
    /// Player scale requested by scripts; starts at one.
    pub(crate) player_scale: f32,

    /// Whether the exit conversation has been started.
    pub(crate) exit_conversation_started: bool,
}

/// Session plugins and previously occupied opening trigger volumes.
pub(crate) struct SessionPersistence {
    /// Plugin names recorded in saves written by this session.
    pub(crate) plugins: Vec<String>,

    /// Previously occupied opening trigger volumes.
    pub(crate) opening_triggers: HashSet<FormId>,
}

/// The world, physics, character and fixed step in one unit.
pub struct Session {
    /// Shared world, deferred cells, cell window and active imposters.
    world_state: SessionWorld,

    /// Owns bodies, colliders and the fixed-step integration state.
    physics: PhysicsWorld,

    /// Player cell identity, capsule, pose, flight and jump state.
    player: PlayerState,

    /// Clock, calendar, time multipliers and play-time accounting.
    time: SessionTime,

    /// Climate, region and forced weather selection with transition state.
    weather: WeatherState,

    /// ObScript quest instances, locals and dynamic reference state.
    script: ScriptRuntime,

    /// Player identity, character creation and progression state.
    character_sheet: CharacterSheet,

    /// Script actions waiting for the host to consume.
    script_actions: Vec<ScriptAction>,

    /// Opening dialogue state.
    dialogue: dialogue::DialogueState,

    /// Opening modal UI state.
    opening_ui: opening_ui::OpeningUi,

    /// Runtime scale and opening conversation flags.
    flags: SessionFlags,

    /// Plugin and opening-trigger tracking.
    persistence: SessionPersistence,
}

/// Acquires write access to the shared session world.
pub(crate) fn lock_world(world: &RwLock<World>) -> RwLockWriteGuard<'_, World> {
    world.write().unwrap_or_else(PoisonError::into_inner)
}

#[bon::bon]
impl Session {
    /// Builds a session for one cell and cell window radius.
    ///
    /// The player bound defaults to the engine's fallback humanoid extents when
    /// omitted. Move speed, jump height and gravity come from the loaded world's
    /// game settings.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn open(
        world: World,
        cell_id: FormId,
        cell_radius: i32,

        #[builder(default = CharacterConfig::fallback_half_extents())] half_extents: Extents,
    ) -> Result<Self> {
        let shared = Arc::new(RwLock::new(world));

        Self::build(shared, None, cell_id, cell_radius, half_extents)
    }

    /// Builds a session over an eagerly indexed world with deferred cell payloads.
    ///
    /// The initial cell window is materialised before the session starts; later
    /// cell transitions load only cells entering the window.
    pub(crate) fn new_with_cells(
        mut world: World,
        mut cells: DeferredCells,
        cell_id: FormId,
        cell_radius: i32,
        half_extents: Extents,
    ) -> Result<Self> {
        cells.preload_script_references(&mut world)?;

        let cell = world
            .cell_by_id(cell_id)
            .ok_or(SessionError::MissingCell { cell: cell_id })?;

        cells.ensure_window(&mut world, cell, cell_radius)?;
        cells.preload_spawn_references(&mut world, cell)?;

        let shared = Arc::new(RwLock::new(world));
        let worker = DeferredCellWorker::builder()
            .world(Arc::clone(&shared))
            .cells(cells)
            .build()
            .map_err(|source| SessionError::CellWorker { source })?;

        Self::build(shared, Some(worker), cell_id, cell_radius, half_extents)
    }

    /// Locks the shared world for reading, recovering after a worker panic.
    pub(super) fn read_world(&self) -> RwLockReadGuard<'_, World> {
        self.world_state
            .world
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Requests deferred payload materialisation for the current window.
    ///
    /// Decoding and world application run on the named deferred-cell worker;
    /// the frame thread only queues the request and polls completed work.
    fn ensure_window(&mut self, center: CellHandle) -> Result<()> {
        if let Some(cells) = self.world_state.cells.as_mut() {
            cells.request_window(center, self.world_state.cell_radius);
        }

        Ok(())
    }

    /// Polls completed deferred-cell work and logs worker failures.
    fn poll_deferred(&mut self) {
        let Some(cells) = self.world_state.cells.as_mut() else {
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
        self.world_state
            .cells
            .as_ref()
            .map_or(0, DeferredCellWorker::pending_records)
    }

    /// Returns loader counts accumulated by materialised cell payloads.
    #[must_use]
    pub fn loaded_cell_stats(&self) -> openfnv_loader::LoadStats {
        self.world_state
            .cells
            .as_ref()
            .map_or_else(Default::default, DeferredCellWorker::stats)
    }

    /// Returns how many cells have had deferred payload materialised.
    #[must_use]
    pub fn loaded_cell_count(&self) -> usize {
        self.world_state
            .cells
            .as_ref()
            .map_or(0, DeferredCellWorker::loaded_cell_count)
    }

    /// Returns the deferred payload revision used to invalidate worker windows.
    #[must_use]
    pub fn cell_payload_revision(&self) -> u64 {
        self.world_state
            .cells
            .as_ref()
            .map_or(0, DeferredCellWorker::revision)
    }

    /// Returns whether a deferred cell window is still being materialised.
    #[must_use]
    pub fn cell_window_pending(&self) -> bool {
        self.world_state
            .cells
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

        let controls = self.script.player_controls();
        let input = gate_input(input, controls);

        if !controls.looking {
            self.apply_look(input.look);
        }

        let scaled_elapsed = self.time.advance(delta);
        self.decay_weather_flash(delta);

        if self.player.flying {
            player::fly::fly(
                &mut self.physics,
                &mut self.player.character,
                self.player.rotation,
                input,
                scaled_elapsed,
            );
            self.player.clear_jump();
            self.update_cell();
            self.update_weather();
            self.update_scripts(Seconds::new(scaled_elapsed));

            return;
        }

        self.player.latch_jump(input.jump);
        self.update_swimming();

        if self.player.physics_pending {
            self.update_cell();
            self.update_weather();
            self.update_scripts(Seconds::new(scaled_elapsed));

            return;
        }

        let plan = self.time.step_plan(scaled_elapsed);
        let speed_scale = if input.sprint { SPRINT_MULTIPLIER } else { 1.0 };

        for index in 0..plan.steps.value() {
            let direction = self.direction(input);
            let jump = self.player.jump_for_step(index);

            self.physics.move_character(
                &mut self.player.character,
                direction,
                jump,
                speed_scale,
                plan.quantum,
            );
            self.physics.step(plan.quantum);
        }

        if plan.steps.value() > 0 {
            self.player.clear_jump();
        }

        if input.activate {
            self.activate();
        }

        self.update_cell();
        self.update_weather();
        self.update_scripts(Seconds::new(scaled_elapsed));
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
