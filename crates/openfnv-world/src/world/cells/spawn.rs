//! Cell entry placement matching the engine's centre-on-cell search.

use openfnv_core::{FormId, GameUnits};
use openfnv_data::{CellGrid, Position, Rotation, Transform};

use crate::cell::{Cell, CellHandle, Spawn};
use crate::form::FormHandle;
use crate::reference::ReferenceHandle;
use crate::world::{GridKey, World};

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
    teleport: Option<Transform>,

    /// First usable static reference position.
    static_reference: Option<Position>,

    /// Last usable reference position.
    any: Option<Position>,
}

impl World {
    /// Returns the cell's centre-on-cell entry pose.
    ///
    /// The search starts from the cell centre, then takes the first usable
    /// `COCMarkerHeading`, door teleport destination, `XMarkerHeading`,
    /// `XMarker`, static reference or any reference in cell reference order.
    /// Exterior cells also include persistent references positioned in their
    /// grid square. Deleted references are skipped. In an exterior cell the
    /// final height is raised to the land and water height when land is
    /// present.
    #[must_use]
    pub fn entry_spawn(&self, cell: CellHandle) -> Option<Spawn> {
        let cell = self.cells.get(cell)?;
        let grid = cell.grid();
        let size = CellGrid::world_size().value();
        let half = size / 2.0;
        let center = Position::from_xy(
            grid.map_or(half, |value| value.x as f32 * size + half),
            grid.map_or(half, |value| value.y as f32 * size + half),
        );
        let mut transform = Transform::new(center, Rotation::default());
        let placement = self.scan_cell(cell, grid);

        if let Some(found) = placement.coc {
            transform = found;
        } else if let Some(found) = placement.teleport {
            transform = found;
        } else if let Some(found) = placement.heading {
            transform = found;
        } else if let Some(found) = placement.plain {
            transform.position = found.position;
        } else if let Some(position) = placement.static_reference.or(placement.any) {
            transform.position = position;
        }

        self.clamp_exterior_height(cell, grid, &mut transform);

        Some(Spawn { transform })
    }

    /// Returns the far-side load-door FormIDs that entry spawn may follow.
    ///
    /// References are visited in the same usable order and cell/persistent
    /// scope as [`Self::entry_spawn`]. Deleted and out-of-cell references are
    /// skipped.
    #[must_use]
    pub fn entry_spawn_door_targets(&self, cell: CellHandle) -> Vec<FormId> {
        let Some(cell) = self.cells.get(cell) else {
            return Vec::new();
        };
        let grid = cell.grid();

        self.spawn_references(cell, grid)
            .into_iter()
            .filter_map(|reference| reference.data().teleport.map(|link| link.door))
            .collect()
    }

    /// Scans a cell's references in cell list order for entry candidates.
    ///
    /// An exterior cell also includes persistent references whose position
    /// falls inside its grid square, such as the worldspace's persistent
    /// marker and door references.
    fn scan_cell(&self, cell: &Cell, grid: Option<CellGrid>) -> Placement {
        let mut placement = Placement::default();

        for reference in self.spawn_references(cell, grid) {
            let data = reference.data();
            let point = data.transform.position;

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

    /// Returns usable references in spawn scan order, excluding deleted forms
    /// and positions outside the cell.
    fn spawn_references(
        &self,
        cell: &Cell,
        grid: Option<CellGrid>,
    ) -> Vec<&crate::reference::Reference> {
        let mut references = Vec::new();

        for handle in self.spawn_handles(cell, grid) {
            let Some(reference) = self.references.get(handle) else {
                continue;
            };
            let Some(form) = self.forms.get(reference.form()) else {
                continue;
            };

            if form.flags() & DELETED_FORM_FLAG != 0 {
                continue;
            }

            if !position_fits(grid, reference.data().transform.position) {
                continue;
            }

            references.push(reference);
        }

        references
    }

    /// Collects the cell's references plus persistent references at its grid,
    /// newest first to match the engine's head-inserted reference list.
    fn spawn_handles(&self, cell: &Cell, grid: Option<CellGrid>) -> Vec<ReferenceHandle> {
        let mut handles = cell.references().to_vec();

        if let Some(grid) = grid
            && let Some(bucket) = self.references.reference_buckets.get(&GridKey::new(
                cell.worldspace(),
                grid.x,
                grid.y,
            ))
        {
            handles.extend_from_slice(bucket);
        }

        handles.sort_by_key(|handle| handle.slot());
        handles.dedup();
        handles.reverse();

        handles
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
        let destination = target_link.transform;

        if position_fits(grid, destination.position) {
            placement.teleport = Some(destination);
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
        let size = CellGrid::world_size().value();
        let local_x = transform.position.x - grid.x as f32 * size;
        let local_y = transform.position.y - grid.y as f32 * size;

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
