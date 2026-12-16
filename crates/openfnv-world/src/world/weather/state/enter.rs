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
            && Some(climate) != self.climate
        {
            self.change_climate(climate);
        }

        let Some(space) = worldspace else {
            self.entered_cell = Some(cell);
            self.entered_worldspace = None;

            return;
        };

        self.region = world
            .cell_region_at_handle(cell, space, position)
            .map(|(handle, _)| handle);
        self.entered_cell = Some(cell);
        self.entered_worldspace = worldspace;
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
        if self.climate != Some(climate) {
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
    pub(super) fn change_climate(&mut self, climate: FormHandle) {
        self.climate = Some(climate);
        self.default_weather = None;
        self.region_weathers.clear();
        self.override_weather = None;
        self.current = None;
        self.previous = None;
        self.sped_up = None;
        self.reroll = true;
        self.percent = 1.0;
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
            if self.entered_cell != Some(cell) || self.entered_worldspace != worldspace {
                if worldspace.is_some() {
                    self.select_cell_region(world, cell, worldspace, position);
                }

                self.entered_cell = Some(cell);
                self.entered_worldspace = worldspace;
            }

            return;
        }

        let Some(space) = worldspace else {
            return;
        };

        if self.entered_worldspace != Some(space) || self.entered_cell.is_some() {
            self.region = position.and_then(|point| {
                world
                    .region_at_handle(space, point)
                    .map(|(handle, _)| handle)
            });
            self.entered_cell = None;
            self.entered_worldspace = Some(space);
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
            self.region = None;

            return;
        };

        self.region = world
            .cell_region_at_handle(cell, space, point)
            .map(|(handle, _)| handle);
    }
}
