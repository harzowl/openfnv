//! The bounded set of cells currently loaded around the player.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_formats::FormId;

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::cell::PendingCell;
use super::loaded::LoadedCell;
use super::ring;

/// The bounded set of cells currently loaded around the player.
#[derive(Resource)]
pub(super) struct CellRingState {
    /// Whether the loaded target is an exterior or interior cell.
    pub(super) space: Option<CellSpace>,

    /// FormID of the worldspace the cell index was built for.
    pub(super) worldspace: Option<FormId>,

    /// Cell the ring is centred on.
    pub(super) center: Option<CellCoord>,

    /// Radius of the full-detail ring, in cells.
    pub(super) radius: i32,

    /// Loaded cells by coordinate.
    pub(super) loaded: BTreeMap<CellCoord, LoadedCell>,

    /// Cells waiting for or receiving incremental spawning.
    pub(super) pending: BTreeMap<CellCoord, PendingCell>,

    /// Exterior cell lookup by grid coordinate.
    pub(super) cells: Option<Arc<query::CellIndex>>,

    /// Root of references that outlive their cell.
    pub(super) persistent_root: Option<Entity>,

    /// Persistent reference FormIDs already spawned.
    pub(super) persistent: BTreeSet<FormId>,

    /// The loaded interior cell, when the target is interior.
    pub(super) interior: Option<LoadedCell>,

    /// Cell centre of the currently spawned LOD.
    pub(super) lod_center: Option<CellCoord>,

    /// Cells whose full-detail terrain is visible.
    pub(super) terrain_drawn: BTreeSet<CellCoord>,

    /// Cells whose full-detail objects have loaded and finished fading in.
    pub(super) object_drawn: BTreeSet<CellCoord>,

    /// Cells whose object fade finished before their load did.
    pub(super) fade_done: BTreeSet<CellCoord>,

    /// Bumped when `drawn` changes.
    pub(super) drawn_revision: u64,

    /// Drawn revision the LOD mask was built for.
    pub(super) lod_drawn_revision: u64,
}

impl CellRingState {
    /// Marks every loaded cell as drawn for terrain and object LOD.
    pub(super) fn mark_loaded(&mut self) {
        self.terrain_drawn = self.loaded.keys().copied().collect();
        self.object_drawn = self.loaded.keys().copied().collect();
    }
}

impl Default for CellRingState {
    fn default() -> Self {
        Self {
            space: None,
            worldspace: None,
            center: None,
            radius: ring::DEFAULT_RADIUS,
            loaded: BTreeMap::new(),
            pending: BTreeMap::new(),
            cells: None,
            persistent_root: None,
            persistent: BTreeSet::new(),
            interior: None,
            lod_center: None,
            terrain_drawn: BTreeSet::new(),
            object_drawn: BTreeSet::new(),
            fade_done: BTreeSet::new(),
            drawn_revision: 0,
            lod_drawn_revision: 0,
        }
    }
}
