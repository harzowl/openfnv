//! Load-door teleport, collision rebuild and cell-window tracking.

use openfnv_core::{FormId, Position};

use openfnv_physics::PhysicsWorld;
use openfnv_world::{CellHandle, ReferenceHandle};

use super::access::player_rotation;
use super::{Session, terrain};

impl Session {
    /// Enters a cell's weather region against the shared world.
    fn enter_weather_cell(&mut self, cell: CellHandle, target: Position) {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.weather
            .enter_cell(&world, cell, self.worldspace, target);
    }

    /// Recomputes the imposter references listed by the cell's active regions.
    pub(super) fn enter_imposter_cell(&mut self, cell: CellHandle, target: Position) {
        self.active_imposters.clear();

        let Some(worldspace) = self.worldspace else {
            return;
        };

        let references = {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            world.cell_imposter_refs_at(cell, worldspace, target)
        };

        self.active_imposters.extend(references);
    }

    /// Returns a placed reference handle for a FormID.
    pub(super) fn reference_handle(&self, form: FormId) -> Option<ReferenceHandle> {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let form = world.form(form)?;

        world.reference_by_form(form)
    }

    /// Returns the cell owning a reference handle.
    fn reference_cell(&self, handle: ReferenceHandle) -> Option<CellHandle> {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .reference(handle)
            .map(openfnv_world::Reference::cell)
    }

    /// Moves the player through one load-door link.
    pub(super) fn teleport(&mut self, teleport: openfnv_data::Teleport) -> bool {
        let _span = tracing::trace_span!("teleport_door", door = teleport.door.raw()).entered();
        tracing::info!(door = teleport.door.raw(), "using load door");

        let destination = self
            .reference_handle(teleport.door)
            .and_then(|handle| self.reference_cell(handle));
        let cell = match destination {
            Some(cell) => cell,
            None => {
                let Some(target_cell) = self
                    .cells
                    .as_ref()
                    .and_then(|cells| cells.reference_cell(teleport.door))
                else {
                    return false;
                };
                let Some(cell) = self
                    .world
                    .read()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .cell_by_id(target_cell)
                else {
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

        let position = Position::new(
            teleport.transform.position.x,
            teleport.transform.position.y,
            teleport.transform.position.z + self.character.center_height(),
        );

        self.physics
            .teleport_character(&mut self.character, position);
        self.cell = cell;
        self.cell_id = cell_id;
        self.worldspace = worldspace;
        self.rotation = player_rotation(teleport.transform.rotation);
        self.physics_pending = true;

        let target = teleport.transform.position;
        self.enter_weather_cell(cell, target);
        self.enter_imposter_cell(cell, target);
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

        let gravity = openfnv_core::Acceleration::new(0.0, 0.0, self.character.config().gravity);
        self.physics = PhysicsWorld::new(gravity);

        let terrain = {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            terrain::snapshot_window_terrain(&world, self.cell, self.cell_radius)
        };

        let stats = terrain::add_window_terrain_snapshot(&mut self.physics, &terrain);

        if stats.rejected > 0 {
            tracing::warn!(rejected = stats.rejected, "terrain colliders rejected");
        }

        self.character = self
            .physics
            .add_character(position, *self.character.config());
    }

    /// Moves the current cell to the grid square under the character.
    pub(super) fn update_cell(&mut self) {
        let Some(worldspace) = self.worldspace else {
            return;
        };

        let Some(position) = self.physics.character_position(&self.character) else {
            return;
        };

        let grid = openfnv_data::CellGrid::containing(position);
        let x = grid.x;
        let y = grid.y;

        let next = {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(cell) = world.cell_in_grid(worldspace, x, y) else {
                return;
            };

            if cell == self.cell {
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

        self.cell = cell;
        self.cell_id = cell_id;
        self.enter_weather_cell(cell, position);
        self.enter_imposter_cell(cell, position);
    }
}
