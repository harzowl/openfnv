//! Region lookup by world position.

use openfnv_core::Position;
use openfnv_data::{RecordKind, Region, RegionPoint};

use crate::cell::CellHandle;
use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Requires a `REGN` form.
    pub fn set_region(&mut self, form: FormHandle, value: Region) -> Result<()> {
        self.require_kind(form, RecordKind::Region)?;

        if self.regions.insert(form, value).is_none() {
            self.region_order.push(form);
        }

        Ok(())
    }

    /// Returns a region by form, or `None` when absent.
    #[must_use]
    pub fn region_data(&self, form: FormHandle) -> Option<&Region> {
        self.regions.get(&form)
    }

    /// Returns the highest-weight region containing a point in a worldspace.
    ///
    /// Ties keep the first loaded region. Callers that have a cell should
    /// use [`Self::cell_region_at`] to follow the cell's `XCLR` list.
    #[must_use]
    pub fn region_at(&self, worldspace: FormHandle, point: Position) -> Option<&Region> {
        self.region_at_handle(worldspace, point)
            .map(|(_, region)| region)
    }

    /// Returns the highest-weight region handle and data at a point.
    #[must_use]
    pub fn region_at_handle(
        &self,
        worldspace: FormHandle,
        position: Position,
    ) -> Option<(FormHandle, &Region)> {
        let (worldspace_id, point) = self.region_query(worldspace, position)?;

        self.highest_weight_region(worldspace_id, point, self.regions())
    }

    /// Resolves a worldspace and point for region containment checks.
    fn region_query(
        &self,
        worldspace: FormHandle,
        position: Position,
    ) -> Option<(openfnv_core::FormId, RegionPoint)> {
        Some((
            self.form_data(worldspace)?.id(),
            RegionPoint {
                x: position.x,
                y: position.y,
            },
        ))
    }

    /// Returns the highest-weight matching region from an ordered candidate list.
    fn highest_weight_region<'a>(
        &self,
        worldspace_id: openfnv_core::FormId,
        point: RegionPoint,
        regions: impl Iterator<Item = (FormHandle, &'a Region)>,
    ) -> Option<(FormHandle, &'a Region)> {
        let mut best: Option<(FormHandle, &'a Region, f32)> = None;

        for (handle, region) in regions {
            if region.worldspace != Some(worldspace_id) || !region.contains(point) {
                continue;
            }

            let weight = region.weight(point);

            if weight > 0.0 && best.is_none_or(|(_, _, best_weight)| weight > best_weight) {
                best = Some((handle, region, weight));
            }
        }

        best.map(|(handle, region, _)| (handle, region))
    }

    /// Returns the weather region selected by a cell's `XCLR` list at a point.
    ///
    /// The engine adds each listed region to the head of the cell's list, so
    /// the selection walks the list in reverse file order. A region with
    /// weather data replaces a kept region without weather data, an override
    /// entry replaces a non-override one, and among equal override state the
    /// higher priority wins; equal entries keep the first seen.
    #[must_use]
    pub fn cell_region_at(
        &self,
        cell: CellHandle,
        worldspace: FormHandle,
        point: Position,
    ) -> Option<&Region> {
        self.cell_region_at_handle(cell, worldspace, point)
            .map(|(_, region)| region)
    }

    /// Returns imposter reference FormIDs from the cell's active regions.
    ///
    /// A region is active when it appears in the cell's `XCLR` list, belongs
    /// to the worldspace and contains the position. Every active region's
    /// imposter list contributes in cell list order.
    #[must_use]
    pub fn cell_imposter_refs_at(
        &self,
        cell: CellHandle,
        worldspace: FormHandle,
        position: Position,
    ) -> Vec<openfnv_core::FormId> {
        let Some(cell) = self.cells.get(cell) else {
            return Vec::new();
        };
        let Some(worldspace_id) = self.form_data(worldspace).map(|form| form.id()) else {
            return Vec::new();
        };
        let point = RegionPoint {
            x: position.x,
            y: position.y,
        };
        let mut references = Vec::new();

        for region_id in cell.regions() {
            if let Some((_, region)) = self.containing_region(*region_id, worldspace_id, point) {
                references.extend(region.imposter_refs.iter().copied());
            }
        }

        references
    }

    /// Returns one listed region when it belongs to the worldspace and contains
    /// the point.
    fn containing_region(
        &self,
        region_id: openfnv_core::FormId,
        worldspace_id: openfnv_core::FormId,
        point: RegionPoint,
    ) -> Option<(FormHandle, &Region)> {
        let handle = self.form(region_id)?;
        let region = self.region_data(handle)?;

        (region.worldspace == Some(worldspace_id) && region.contains(point))
            .then_some((handle, region))
    }

    /// Returns the cell-selected region handle and data at a point.
    #[must_use]
    pub fn cell_region_at_handle(
        &self,
        cell: CellHandle,
        worldspace: FormHandle,
        position: Position,
    ) -> Option<(FormHandle, &Region)> {
        let cell = self.cells.get(cell)?;
        let (worldspace_id, point) = self.region_query(worldspace, position)?;
        let mut kept: Option<(FormHandle, &Region)> = None;

        for region_id in cell.regions().iter().rev() {
            let Some((handle, region)) = self.containing_region(*region_id, worldspace_id, point)
            else {
                continue;
            };

            if kept.is_none_or(|(_, current)| weather_region_replaces(region, current)) {
                kept = Some((handle, region));
            }
        }

        kept
    }
}

/// Returns whether a candidate weather region replaces the kept region.
fn weather_region_replaces(candidate: &Region, current: &Region) -> bool {
    let candidate_weather = !candidate.weathers.is_empty();
    let current_weather = !current.weathers.is_empty();

    candidate_weather
        && (!current_weather
            || (candidate.weather_override && !current.weather_override)
            || (candidate.weather_override == current.weather_override
                && candidate.weather_priority > current.weather_priority))
}
