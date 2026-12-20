//! Session construction from a shared world, spawn pose and script runtime.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError, RwLock};

use openfnv_core::{Acceleration, Extents, FormId, GameTime, Position};
use openfnv_loader::DeferredCellWorker;
use openfnv_physics::{CharacterConfig, PhysicsClock, PhysicsWorld};
use openfnv_world::{WeatherState, World};

use super::{
    DEFAULT_GAME_HOUR, DEFAULT_TIME_SCALE, Session, character_config, dialogue, opening_ui,
    player_rotation, terrain, world,
};
use crate::character::CharacterSheet;
use crate::error::{Result, SessionError};
use openfnv_obscript::ScriptRuntime;

impl Session {
    /// Builds session state from a shared runtime world.
    pub(super) fn build(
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

        let worldspace = world.cell(cell).and_then(|cell| cell.worldspace());

        if worldspace.is_some() {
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
        }

        let spawn = world
            .entry_spawn(cell)
            .ok_or(SessionError::MissingSpawn { cell: cell_id })?;

        let time_scale = world
            .global_by_editor_id("TimeScale")
            .map_or(DEFAULT_TIME_SCALE, |global| global.value);

        let mut weather = WeatherState::new();

        let spawn_position = spawn.transform.position;
        weather.enter_cell(world, cell, worldspace, spawn_position);

        if let Some(mode) = world::sky_mode(world, cell, worldspace) {
            weather.update_mode(world, mode, GameTime::from_hours(DEFAULT_GAME_HOUR));
        }

        let config = character_config(
            world,
            half_extents.unwrap_or(CharacterConfig::fallback_half_extents()),
            1.0,
        );
        let terrain = terrain::snapshot_window_terrain(world, cell, cell_radius);
        let script = ScriptRuntime::new(world);
        let character_sheet = CharacterSheet::for_world(world);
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
            actor_characters: std::collections::BTreeMap::new(),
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
            character_sheet,
            player_scale: 1.0,
            script_actions: Vec::new(),
            dialogue: dialogue::DialogueState::default(),
            opening_ui: opening_ui::OpeningUi::default(),
            opening_triggers: HashSet::new(),
            opening_started: false,
            exit_conversation_started: false,
            ai: super::ai::AiState::default(),
            furniture_markers: std::collections::BTreeMap::new(),
        };
        session.enter_imposter_cell(cell, spawn_position);
        session.push_character_profile();
        session.sync_actor_characters();

        Ok(session)
    }
}
