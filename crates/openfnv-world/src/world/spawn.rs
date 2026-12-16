//! Cell entry placement matching the engine's centre-on-cell search.

use openfnv_core::GameUnits;
use openfnv_data::{CELL_SIZE, CellGrid, Position, Rotation, Transform};

use crate::cell::{Cell, CellHandle, Spawn};
use crate::form::FormHandle;
use crate::world::World;

/// Form flag marking a deleted reference.
const DELETED_FORM_FLAG: u32 = 0x20;

/// Built-in `COCMarkerHeading` object ID.
const COC_MARKER_OBJECT_ID: u32 = 0x32;

/// Built-in `XMarkerHeading` object ID.
const X_MARKER_HEADING_OBJECT_ID: u32 = 0x34;

/// Built-in `XMarker` object ID.
const X_MARKER_OBJECT_ID: u32 = 0x3b;

/// Which built-in marker a reference instantiates.
enum Marker {
    /// `COCMarkerHeading`: position and heading.
    Coc,

    /// `XMarkerHeading`: position and heading.
    Heading,

    /// `XMarker`: position only; the default heading stays.
    Plain,
}

/// Candidate placements remembered while scanning the cell in load order.
#[derive(Default)]
struct Placement {
    /// First usable `COCMarkerHeading` transform.
    coc: Option<Transform>,

    /// First usable `XMarkerHeading` transform.
    heading: Option<Transform>,

    /// First usable `XMarker` transform.
    plain: Option<Transform>,

    /// First usable door teleport destination.
    teleport: Option<Position>,

    /// First usable static reference position.
    static_reference: Option<Position>,

    /// Last usable reference position.
    any: Option<Position>,
}

impl World {
    /// Returns the cell's centre-on-cell entry pose.
    ///
    /// The search starts from the cell centre, then takes the first usable
    /// `COCMarkerHeading`, `XMarkerHeading`, `XMarker`, door teleport
    /// destination, static reference or any reference in load order.
    /// Deleted references are skipped. In an exterior cell the final height
    /// is raised to the land and water height when land is present.
    #[must_use]
    pub fn entry_spawn(&self, cell: CellHandle) -> Option<Spawn> {
        let cell = self.cells.get(cell)?;
        let grid = cell.grid();
        let half = CELL_SIZE / 2.0;
        let center = Position::new(
            grid.map_or(half, |value| value.x as f32 * CELL_SIZE + half),
            grid.map_or(half, |value| value.y as f32 * CELL_SIZE + half),
            0.0,
        );
        let mut transform = Transform::new(center, Rotation::default());
        let placement = self.scan_cell(cell, grid);

        if let Some(found) = placement.coc.or(placement.heading) {
            transform = found;
        } else if let Some(found) = placement.plain {
            transform.position = found.position;
        } else if let Some(position) = placement
            .teleport
            .or(placement.static_reference)
            .or(placement.any)
        {
            transform.position = position;
        }

        self.clamp_exterior_height(cell, grid, &mut transform);

        Some(Spawn { transform })
    }

    /// Scans a cell's references in load order for entry candidates.
    fn scan_cell(&self, cell: &Cell, grid: Option<CellGrid>) -> Placement {
        let mut placement = Placement::default();

        for &handle in cell.references() {
            let Some(reference) = self.references.get(handle) else {
                continue;
            };
            let Some(form) = self.forms.get(reference.form()) else {
                continue;
            };

            if form.flags() & DELETED_FORM_FLAG != 0 {
                continue;
            }

            let data = reference.data();
            let point = data.transform.position;

            if !position_fits(grid, point) {
                continue;
            }

            self.record_marker(reference.base(), &mut placement, &data.transform);
            self.record_teleport(reference, grid, &mut placement);

            if placement.static_reference.is_none()
                && self
                    .forms
                    .get(reference.base())
                    .is_some_and(|base| base.kind() == openfnv_data::RecordKind::Static)
            {
                placement.static_reference = Some(point);
            }

            placement.any = Some(point);
        }

        placement
    }

    /// Records a usable marker reference in the matching priority slot.
    fn record_marker(&self, base: FormHandle, placement: &mut Placement, transform: &Transform) {
        let Some(kind) = self.marker_kind(base) else {
            return;
        };

        match kind {
            Marker::Coc => {
                placement.coc.get_or_insert(*transform);
            }
            Marker::Heading => {
                placement.heading.get_or_insert(*transform);
            }
            Marker::Plain => {
                placement.plain.get_or_insert(*transform);
            }
        }
    }

    /// Resolves which built-in marker a base form is.
    fn marker_kind(&self, base: FormHandle) -> Option<Marker> {
        let form = self.forms.get(base)?;

        if form.id().plugin_id().raw() != 0 {
            return None;
        }

        match form.id().object_id().raw() {
            COC_MARKER_OBJECT_ID => Some(Marker::Coc),
            X_MARKER_HEADING_OBJECT_ID => Some(Marker::Heading),
            X_MARKER_OBJECT_ID => Some(Marker::Plain),
            _ => None,
        }
    }

    /// Records the far side of the first usable load door.
    fn record_teleport(
        &self,
        reference: &crate::reference::Reference,
        grid: Option<CellGrid>,
        placement: &mut Placement,
    ) {
        if placement.teleport.is_some() {
            return;
        }

        let Some(link) = reference.data().teleport else {
            return;
        };
        let Some(target) = self
            .form(link.door)
            .and_then(|form| self.reference_by_form(form))
            .and_then(|handle| self.references.get(handle))
        else {
            return;
        };
        let Some(target_link) = target.data().teleport else {
            return;
        };
        let point = target_link.transform.position;

        if position_fits(grid, point) {
            placement.teleport = Some(point);
        }
    }

    /// Raises an exterior entry height to the land and water height.
    fn clamp_exterior_height(
        &self,
        cell: &Cell,
        grid: Option<CellGrid>,
        transform: &mut Transform,
    ) {
        let Some(grid) = grid else {
            return;
        };
        let Some(heights) = cell.landscape().and_then(|land| land.heights.as_ref()) else {
            return;
        };
        let local_x = transform.position.x - grid.x as f32 * CELL_SIZE;
        let local_y = transform.position.y - grid.y as f32 * CELL_SIZE;

        if let Some(land) = heights.sample(GameUnits::new(local_x), GameUnits::new(local_y)) {
            let water = self.cell_water_height_of(cell);
            let floor = water.map_or(land, |value| land.max(value));

            if transform.position.z < floor {
                transform.position.z = floor;
            }
        }
    }
}

/// Returns whether a point lies inside the cell, with interiors accepting any.
fn position_fits(grid: Option<CellGrid>, point: Position) -> bool {
    let Some(grid) = grid else {
        return true;
    };

    if !point.x.is_finite() || !point.y.is_finite() {
        return false;
    }

    let x = (point.x as i32) >> 12;
    let y = (point.y as i32) >> 12;

    x == grid.x && y == grid.y
}
