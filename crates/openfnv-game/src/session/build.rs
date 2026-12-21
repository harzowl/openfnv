//! Session construction from a shared world, spawn pose and script runtime.

use std::collections::HashSet;
use std::sync::{Arc, PoisonError, RwLock};

use openfnv_core::{Acceleration, Extents, FormId, GameTime, Position};
use openfnv_loader::DeferredCellWorker;
use openfnv_physics::PhysicsWorld;
use openfnv_world::{WeatherState, World};

use super::{
    DEFAULT_GAME_HOUR, DEFAULT_TIME_SCALE, PlayerState, Session, SessionTime, character_config,
    dialogue, opening_ui, player_rotation, terrain, world,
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
        half_extents: Extents,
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

        let config = character_config(world, half_extents, 1.0);
        let terrain = terrain::TerrainWindowSnapshot::builder()
            .world(world)
            .cell(cell)
            .radius(cell_radius)
            .build();
        let script = ScriptRuntime::new(world);
        let character_sheet = CharacterSheet::for_world(world);
        drop(guard);

        let gravity = Acceleration::new(0.0, 0.0, config.gravity);
        let mut physics = PhysicsWorld::new(gravity);
        let terrain_stats = terrain::TerrainAddStats::add_to(&mut physics, &terrain);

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

        let player = PlayerState::new(
            cell,
            cell_id,
            worldspace,
            character,
            player_rotation(spawn.transform.rotation),
        );
        let time = SessionTime::new(time_scale, DEFAULT_GAME_HOUR);
        let mut session = Self {
            world_state: super::SessionWorld {
                world: shared,
                cells,
                cell_radius,
                active_imposters: HashSet::new(),
            },
            physics,
            player,
            time,
            weather,
            script,
            character_sheet,
            script_actions: Vec::new(),
            dialogue: dialogue::DialogueState::default(),
            opening_ui: opening_ui::OpeningUi::default(),
            flags: super::SessionFlags {
                player_scale: 1.0,
                exit_conversation_started: false,
            },
            persistence: super::SessionPersistence {
                plugins: vec!["FalloutNV.esm".to_string()],
                opening_triggers: HashSet::new(),
            },
        };
        session.enter_imposter_cell(cell, spawn_position);
        session.push_character_profile();

        Ok(session)
    }
}
