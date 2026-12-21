//! Cell entry region and climate selection.

use openfnv_core::{FormId, GameTime, Position};

use crate::world::World;

use super::{CellHandle, DEFAULT_CLIMATE_ID, FormHandle, SkyMode, WeatherState};

impl WeatherState {
    /// Enters a cell, choosing its climate and weather region.
    ///
    /// Exteriors select the worldspace climate and clear the region before
    /// walking the cell's `XCLR` regions in reverse. An interior with `DATA`
    /// flag `0x80` may select its `XCCM` climate and keeps the existing
    /// region. A new climate clears weather and override and rerolls at once.
    pub fn enter_cell(
        &mut self,
        world: &World,
        cell: CellHandle,
        worldspace: Option<FormHandle>,
        position: Position,
    ) {
        let Some(cell_data) = world.cell(cell) else {
            return;
        };
        let default_climate = world.form(FormId::from_raw(DEFAULT_CLIMATE_ID));
        let climate = match worldspace {
            Some(space) => world
                .worldspace_data(space)
                .and_then(|space| space.climate)
                .and_then(|id| world.form(id))
                .or(default_climate),
            None if cell_data.data().named.flags & 0x80 != 0 => {
                cell_data.data().climate.and_then(|id| world.form(id))
            }
            None => None,
        };

        if let Some(climate) = climate
            && Some(climate) != self.selection.climate
        {
            self.change_climate(climate);
        }

        let Some(space) = worldspace else {
            self.routing.entered_cell = Some(cell);
            self.routing.entered_worldspace = None;

            return;
        };

        self.selection.region = world
            .cell_region_at_handle(cell, space, position)
            .map(|hit| hit.handle);
        self.routing.entered_cell = Some(cell);
        self.routing.entered_worldspace = worldspace;
    }

    /// Advances weather selection and transition percentage for one hour.
    ///
    /// With a cell, `worldspace` and `position` enter that cell once; later
    /// updates keep the selected region until the cell changes. Without a
    /// cell the geometric region is selected once per worldspace.
    pub fn update(
        &mut self,
        world: &World,
        climate: FormHandle,
        cell: Option<CellHandle>,
        worldspace: Option<FormHandle>,
        position: Option<Position>,
        hour: GameTime,
    ) {
        if self.selection.climate != Some(climate) {
            self.change_climate(climate);
        }

        self.enter_region_once(world, cell, worldspace, position);

        let mode = if worldspace.is_some() {
            SkyMode::Exterior
        } else {
            SkyMode::InteriorSky
        };

        self.update_mode(world, mode, hour);
    }

    /// Clears weather, override and reroll state for a new climate.
    pub(crate) fn change_climate(&mut self, climate: FormHandle) {
        self.selection.climate = Some(climate);
        self.selection.default_weather = None;
        self.selection.region_weathers.clear();
        self.selection.override_weather = None;
        self.transition.current = None;
        self.transition.previous = None;
        self.transition.sped_up = None;
        self.routing.reroll = true;
        self.transition.percent = 1.0;
    }

    /// Selects a cell or geometric region once when entering new territory.
    fn enter_region_once(
        &mut self,
        world: &World,
        cell: Option<CellHandle>,
        worldspace: Option<FormHandle>,
        position: Option<Position>,
    ) {
        if let Some(cell) = cell {
            if self.routing.entered_cell != Some(cell)
                || self.routing.entered_worldspace != worldspace
            {
                if worldspace.is_some() {
                    self.select_cell_region(world, cell, worldspace, position);
                }

                self.routing.entered_cell = Some(cell);
                self.routing.entered_worldspace = worldspace;
            }

            return;
        }

        let Some(space) = worldspace else {
            return;
        };

        if self.routing.entered_worldspace != Some(space) || self.routing.entered_cell.is_some() {
            self.selection.region = position
                .and_then(|point| world.region_at_handle(space, point).map(|hit| hit.handle));
            self.routing.entered_cell = None;
            self.routing.entered_worldspace = Some(space);
        }
    }

    /// Selects the region in a cell's `XCLR` list for an exterior cell.
    fn select_cell_region(
        &mut self,
        world: &World,
        cell: CellHandle,
        worldspace: Option<FormHandle>,
        position: Option<Position>,
    ) {
        let (Some(space), Some(point)) = (worldspace, position) else {
            self.selection.region = None;

            return;
        };

        self.selection.region = world
            .cell_region_at_handle(cell, space, point)
            .map(|hit| hit.handle);
    }
}
