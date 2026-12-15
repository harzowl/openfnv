//! Cells and their ordered reference lists.

use openfnv_core::{FormId, Handle};
use openfnv_data::{Cell as CellData, CellGrid, CellLighting, Landscape, Transform};

use crate::form::FormHandle;
use crate::reference::ReferenceHandle;

/// Handle into the world's cell arena; stale after the cell is removed.
pub type CellHandle = Handle<Cell>;

/// A pose where the player can enter a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn {
    /// World position and rotation.
    pub transform: Transform,
}

/// Cell header plus its decoded record, landscape and ordered references.
pub struct Cell {
    /// Own header; its ID keys the world's cell index.
    form: FormHandle,

    /// The containing worldspace, if the cell is exterior.
    worldspace: Option<FormHandle>,

    /// `CELL` fields decoded from the plugin record.
    data: CellData,

    /// References in load order.
    references: Vec<ReferenceHandle>,

    /// Decoded terrain, when the cell has a `LAND` record.
    landscape: Option<Landscape>,

    /// The preferred entry pose, when a marker supplied one.
    spawn: Option<Spawn>,
}

impl Cell {
    /// Starts with no references, landscape or spawn.
    pub(crate) const fn new(
        form: FormHandle,
        worldspace: Option<FormHandle>,
        data: CellData,
    ) -> Self {
        Self {
            form,
            worldspace,
            data,
            references: Vec::new(),
            landscape: None,
            spawn: None,
        }
    }

    /// Header that owns the cell's FormID.
    #[must_use]
    pub const fn form(&self) -> FormHandle {
        self.form
    }

    /// `None` for an interior cell.
    #[must_use]
    pub const fn worldspace(&self) -> Option<FormHandle> {
        self.worldspace
    }

    /// Raw decoded record; later updates go through the world.
    #[must_use]
    pub const fn data(&self) -> &CellData {
        &self.data
    }

    /// Returns the interior lighting from `XCLL`.
    #[must_use]
    pub const fn lighting(&self) -> Option<CellLighting> {
        self.data.lighting
    }

    /// Returns the exterior grid, or `None` for an interior cell.
    #[must_use]
    pub const fn grid(&self) -> Option<CellGrid> {
        self.data.grid
    }

    /// Returns the cell's `XCLR` region forms in file order.
    #[must_use]
    pub fn regions(&self) -> &[FormId] {
        &self.data.regions
    }

    /// Returns the references in load order.
    #[must_use]
    pub fn references(&self) -> &[ReferenceHandle] {
        &self.references
    }

    /// Does not touch references, landscape or spawn.
    pub(crate) fn set_data(&mut self, data: CellData) {
        self.data = data;
    }

    /// The caller is responsible for the worldspace's record kind.
    pub(crate) fn set_worldspace(&mut self, worldspace: Option<FormHandle>) {
        self.worldspace = worldspace;
    }

    /// `None` when no marker supplied a pose.
    #[must_use]
    pub const fn spawn(&self) -> Option<Spawn> {
        self.spawn
    }

    /// Replaces any earlier pose.
    pub(crate) fn set_spawn(&mut self, spawn: Spawn) {
        self.spawn = Some(spawn);
    }

    /// `None` when the cell has no `LAND` record.
    #[must_use]
    pub const fn landscape(&self) -> Option<&Landscape> {
        self.landscape.as_ref()
    }

    /// Replaces any earlier landscape.
    pub(crate) fn set_landscape(&mut self, landscape: Landscape) {
        self.landscape = Some(landscape);
    }

    /// Appends at the end of load order; duplicates are not checked.
    pub(crate) fn push(&mut self, reference: ReferenceHandle) {
        self.references.push(reference);
    }

    /// Removes every entry equal to the handle.
    pub(crate) fn remove(&mut self, reference: ReferenceHandle) {
        self.references.retain(|entry| *entry != reference);
    }
}
