//! Region lookup by world position.

use openfnv_core::{FormId, Position};
use openfnv_data::{RecordKind, Region, RegionPoint};

use crate::cell::CellHandle;
use crate::error::Result;
use crate::form::{FormHandle, FormLink};
use crate::world::World;

/// One region handle paired with its loaded region data.
#[derive(Clone, Copy)]
pub struct RegionHit<'a> {
    /// Handle identifying the region in the form arena.
    pub link: FormLink,

    /// Loaded region data referenced by `handle`.
    pub region: &'a Region,
}
impl std::ops::Deref for RegionHit<'_> {
    type Target = FormLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for RegionHit<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

/// Worldspace and planar point resolved for region containment checks.
struct RegionQuery {
    /// Resolved FormID of the worldspace whose regions are considered.
    worldspace: FormId,

    /// Planar point tested against region polygons.
    point: RegionPoint,
}

impl World {
    /// Requires a `REGN` form.
    pub fn set_region(&mut self, form: FormHandle, value: Region) -> Result<()> {
        self.require_kind(form, RecordKind::Region)?;

        if self.records.regions.insert(form, value).is_none() {
            self.records.region_order.push(form);
        }

        Ok(())
    }

    /// Returns a region by form, or `None` when absent.
    #[must_use]
    pub fn region_data(&self, form: FormHandle) -> Option<&Region> {
        self.records.regions.get(&form)
    }

    /// Returns the highest-weight region containing a point in a worldspace.
    ///
    /// Ties keep the first loaded region. Callers that have a cell should
    /// use [`Self::cell_region_at`] to follow the cell's `XCLR` list.
    #[must_use]
    pub fn region_at(&self, worldspace: FormHandle, point: Position) -> Option<&Region> {
        self.region_at_handle(worldspace, point)
            .map(|hit| hit.region)
    }

    /// Returns the highest-weight region handle and data at a point.
    #[must_use]
    pub fn region_at_handle(
        &self,
        worldspace: FormHandle,
        position: Position,
    ) -> Option<RegionHit<'_>> {
        let query = self.region_query(worldspace, position)?;

        self.highest_weight_region(query.worldspace, query.point, self.regions())
    }

    /// Resolves a worldspace and point for region containment checks.
    fn region_query(&self, worldspace: FormHandle, position: Position) -> Option<RegionQuery> {
        Some(RegionQuery {
            worldspace: self.form_data(worldspace)?.id(),
            point: RegionPoint {
                x: position.x,
                y: position.y,
            },
        })
    }

    /// Returns the highest-weight matching region from an ordered candidate list.
    fn highest_weight_region<'a>(
        &self,
        worldspace_id: FormId,
        point: RegionPoint,
        regions: impl Iterator<Item = RegionHit<'a>>,
    ) -> Option<RegionHit<'a>> {
        let mut best: Option<(FormHandle, &'a Region, f32)> = None;

        for entry in regions {
            let region = entry.region;

            if region.worldspace != Some(worldspace_id) || !region.contains(point) {
                continue;
            }

            let weight = region.weight(point);

            if weight > 0.0 && best.is_none_or(|(_, _, best_weight)| weight > best_weight) {
                best = Some((entry.handle, region, weight));
            }
        }

        best.map(|(handle, region, _)| RegionHit {
            link: FormLink::new(handle),
            region,
        })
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
            .map(|hit| hit.region)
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
    ) -> Vec<FormId> {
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
            if let Some(hit) = self.containing_region(*region_id, worldspace_id, point) {
                references.extend(hit.region.imposter_refs.iter().copied());
            }
        }

        references
    }

    /// Returns one listed region when it belongs to the worldspace and contains
    /// the point.
    fn containing_region(
        &self,
        region_id: FormId,
        worldspace_id: FormId,
        point: RegionPoint,
    ) -> Option<RegionHit<'_>> {
        let handle = self.form(region_id)?;
        let region = self.region_data(handle)?;

        (region.worldspace == Some(worldspace_id) && region.contains(point)).then_some(RegionHit {
            link: FormLink::new(handle),
            region,
        })
    }

    /// Returns the cell-selected region handle and data at a point.
    #[must_use]
    pub fn cell_region_at_handle(
        &self,
        cell: CellHandle,
        worldspace: FormHandle,
        position: Position,
    ) -> Option<RegionHit<'_>> {
        let cell = self.cells.get(cell)?;
        let query = self.region_query(worldspace, position)?;
        let mut kept: Option<RegionHit<'_>> = None;

        for region_id in cell.regions().iter().rev() {
            let Some(hit) = self.containing_region(*region_id, query.worldspace, query.point)
            else {
                continue;
            };

            if kept.is_none_or(|current| weather_region_replaces(hit.region, current.region)) {
                kept = Some(hit);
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
