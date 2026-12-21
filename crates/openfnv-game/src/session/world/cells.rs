//! Load-door teleport, collision rebuild and cell-window tracking.

use openfnv_core::{FormId, Position};

use openfnv_physics::PhysicsWorld;
use openfnv_world::{CellHandle, ReferenceHandle};

use super::super::Session;
use super::super::player::access::player_rotation;
use super::terrain;

impl Session {
    /// Centers the player on an interior or exterior cell, or a worldspace, by editor ID or name.
    pub fn center_on_cell(&mut self, name: &str) -> bool {
        let cell = self.with_world_cell(|world| {
            if let Some(cell) = world.interior_cell_by_editor_id(name) {
                return Some(cell);
            }

            if let Some(cell) = world.cell_by_editor_id(name) {
                return Some(cell);
            }

            world.worldspace_by_editor_id(name).and_then(|space| {
                world
                    .cell_in_grid(space, 0, 0)
                    .or_else(|| world.first_worldspace_cell(space))
            })
        });

        cell.is_some_and(|cell| self.center_on_cell_handle(cell))
    }

    /// Centers the player on an exterior grid cell in the current or first worldspace.
    pub fn center_on_exterior(&mut self, x: i32, y: i32) -> bool {
        let current = self.player.worldspace;
        let cell = self.with_world_cell(|world| {
            let space = current.or_else(|| world.first_worldspace());

            space.and_then(|space| world.cell_in_grid(space, x, y))
        });

        cell.is_some_and(|cell| self.center_on_cell_handle(cell))
    }

    /// Centers the player on an exterior grid cell in a named worldspace.
    pub fn center_on_world(&mut self, worldspace: openfnv_core::FormId, x: i32, y: i32) -> bool {
        let cell = self.with_world_cell(|world| {
            world.form(worldspace).and_then(|space| {
                world
                    .form_data(space)
                    .filter(|form| form.kind() == openfnv_data::RecordKind::Worldspace)
                    .and_then(|_| world.cell_in_grid(space, x, y))
            })
        });

        cell.is_some_and(|cell| self.center_on_cell_handle(cell))
    }

    /// Runs one read-locked cell lookup against the shared world.
    fn with_world_cell(
        &self,
        lookup: impl FnOnce(&openfnv_world::World) -> Option<CellHandle>,
    ) -> Option<CellHandle> {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        lookup(&world)
    }

    /// Teleports the player to a cell's entry pose and updates streaming state.
    fn center_on_cell_handle(&mut self, cell: CellHandle) -> bool {
        let info = {
            let world = self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(value) = world.cell(cell) else {
                return false;
            };
            let Some(form) = world.form_data(value.form()) else {
                return false;
            };
            let Some(spawn) = world.entry_spawn(cell) else {
                return false;
            };

            (form.id(), value.worldspace(), spawn.transform)
        };

        if let Err(error) = self.ensure_window(cell) {
            tracing::warn!(%error, "cell travel window could not be requested");
        }

        self.arrive_in_cell(cell, info.0, info.1, info.2);

        true
    }

    /// Applies one teleport pose, cell identity, weather and imposter state.
    fn arrive_in_cell(
        &mut self,
        cell: CellHandle,
        cell_id: FormId,
        worldspace: Option<openfnv_world::FormHandle>,
        transform: openfnv_data::Transform,
    ) {
        let position = Position::new(
            transform.position.x,
            transform.position.y,
            transform.position.z + self.player.character.center_height(),
        );

        self.physics
            .teleport_character(&mut self.player.character, position);
        self.player.set_cell(cell, cell_id, worldspace);
        self.player.rotation = player_rotation(transform.rotation);
        self.player.physics_pending = true;

        let target = transform.position;
        self.enter_weather_cell(cell, target);
        self.enter_imposter_cell(cell, target);
        self.update_weather();
    }

    /// Enters a cell's weather region against the shared world.
    fn enter_weather_cell(&mut self, cell: CellHandle, target: Position) {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.weather
            .enter_cell(&world, cell, self.player.worldspace, target);
    }

    /// Recomputes the imposter references listed by the cell's active regions.
    pub(crate) fn enter_imposter_cell(&mut self, cell: CellHandle, target: Position) {
        self.world_state.active_imposters.clear();

        let Some(worldspace) = self.player.worldspace else {
            return;
        };

        let references = {
            let world = self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            world.cell_imposter_refs_at(cell, worldspace, target)
        };

        self.world_state.active_imposters.extend(references);
    }

    /// Returns a placed reference handle for a FormID.
    pub(crate) fn reference_handle(&self, form: FormId) -> Option<ReferenceHandle> {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let form = world.form(form)?;

        world.reference_by_form(form)
    }

    /// Returns the cell owning a reference handle.
    fn reference_cell(&self, handle: ReferenceHandle) -> Option<CellHandle> {
        self.world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .reference(handle)
            .map(openfnv_world::Reference::cell)
    }

    /// Moves the player through one load-door link.
    pub(crate) fn teleport(&mut self, teleport: openfnv_data::Teleport) -> bool {
        let _span = tracing::trace_span!("teleport_door", door = teleport.door.raw()).entered();
        tracing::info!(door = teleport.door.raw(), "using load door");

        let destination = self
            .reference_handle(teleport.door)
            .and_then(|handle| self.reference_cell(handle));
        let cell = match destination {
            Some(cell) => cell,
            None => {
                let Some(target_cell) = self
                    .world_state
                    .cells
                    .as_ref()
                    .and_then(|cells| cells.reference_cell(teleport.door))
                else {
                    return false;
                };
                let Some(cell) = self.read_world().cell_by_id(target_cell) else {
                    return false;
                };

                cell
            }
        };

        if let Err(error) = self.ensure_window(cell) {
            tracing::warn!(%error, "load door destination payload could not be loaded");

            return false;
        }

        let (cell_id, worldspace) = {
            let world = self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(form) = world
                .cell(cell)
                .and_then(|cell| world.form_data(cell.form()))
            else {
                return false;
            };
            let worldspace = world.cell(cell).and_then(|cell| cell.worldspace());

            (form.id(), worldspace)
        };

        self.arrive_in_cell(cell, cell_id, worldspace, teleport.transform);

        true
    }

    /// Rebuilds terrain and clears the static colliders for the current window.
    ///
    /// The host adds the new window's static colliders after this call. The
    /// character keeps its position and loses its velocity across the rebuild.
    pub fn reset_static_collision(&mut self) {
        let Some(position) = self.physics.character_position(&self.player.character) else {
            return;
        };

        let gravity =
            openfnv_core::Acceleration::new(0.0, 0.0, self.player.character.config().gravity);
        self.physics = PhysicsWorld::new(gravity);

        let terrain = {
            let world = self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            terrain::TerrainWindowSnapshot::builder()
                .world(&world)
                .cell(self.player.cell)
                .radius(self.world_state.cell_radius)
                .build()
        };

        let stats = terrain::TerrainAddStats::add_to(&mut self.physics, &terrain);

        if stats.rejected > 0 {
            tracing::warn!(rejected = stats.rejected, "terrain colliders rejected");
        }

        self.player.character = self
            .physics
            .add_character(position, *self.player.character.config());
    }

    /// Moves the current cell to the grid square under the character.
    pub(crate) fn update_cell(&mut self) {
        let Some(worldspace) = self.player.worldspace else {
            return;
        };

        let Some(position) = self.physics.character_position(&self.player.character) else {
            return;
        };

        let grid = openfnv_data::CellGrid::containing(position);
        let x = grid.x;
        let y = grid.y;

        let next = {
            let world = self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(cell) = world.cell_in_grid(worldspace, x, y) else {
                return;
            };

            if cell == self.player.cell {
                return;
            }

            let Some(cell_id) = world
                .cell(cell)
                .and_then(|cell| world.form_data(cell.form()))
                .map(openfnv_world::Form::id)
            else {
                return;
            };

            (cell, cell_id)
        };
        let (cell, cell_id) = next;

        if let Err(error) = self.ensure_window(cell) {
            tracing::warn!(%error, "cell payload could not be loaded");

            return;
        }

        let worldspace = self.player.worldspace;
        self.player.set_cell(cell, cell_id, worldspace);
        self.enter_weather_cell(cell, position);
        self.enter_imposter_cell(cell, position);
    }
}
