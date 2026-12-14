//! Region lookup by world position.

use openfnv_data::{RecordKind, Region, RegionPoint};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Requires a `REGN` form.
    pub fn set_region(&mut self, form: FormHandle, value: Region) -> Result<()> {
        self.require_kind(form, RecordKind::Region)?;
        self.regions.insert(form, value);

        Ok(())
    }

    /// Returns a region by form, or `None` when absent.
    #[must_use]
    pub fn region_data(&self, form: FormHandle) -> Option<&Region> {
        self.regions.get(&form)
    }

    /// Returns the highest-weight region containing a point in a worldspace.
    #[must_use]
    pub fn region_at(&self, worldspace: FormHandle, x: f32, y: f32) -> Option<&Region> {
        self.region_at_handle(worldspace, x, y)
            .map(|(_, region)| region)
    }

    /// Returns the highest-weight region handle and data at a point.
    #[must_use]
    pub fn region_at_handle(
        &self,
        worldspace: FormHandle,
        x: f32,
        y: f32,
    ) -> Option<(FormHandle, &Region)> {
        let worldspace_id = self.form_data(worldspace)?.id();
        let point = RegionPoint { x, y };
        let mut best: Option<(FormHandle, &Region, f32)> = None;

        for (handle, region) in self.regions.iter() {
            if region.worldspace != Some(worldspace_id) {
                continue;
            }

            let weight = region.weight(point);

            if weight > 0.0 && best.is_none_or(|(_, _, best_weight)| weight > best_weight) {
                best = Some((*handle, region, weight));
            }
        }

        best.map(|(handle, region, _)| (handle, region))
    }
}
