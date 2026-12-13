//! Cells and their ordered reference lists.

use openfnv_core::Handle;
use openfnv_data::{Cell as CellData, CellGrid, CellLighting, Landscape, Rotation, Vector3};

use crate::form::FormHandle;
use crate::reference::ReferenceHandle;

/// A handle to one cell.
pub type CellHandle = Handle<Cell>;

/// A pose where the player can enter a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn {
    /// World position.
    pub position: Vector3,

    /// World rotation in radians.
    pub rotation: Rotation,
}

/// A runtime cell.
pub struct Cell {
    /// The cell's form header.
    form: FormHandle,

    /// The containing worldspace, if the cell is exterior.
    worldspace: Option<FormHandle>,

    /// The decoded cell definition.
    data: CellData,

    /// References in load order.
    references: Vec<ReferenceHandle>,

    /// Decoded terrain, when the cell has a `LAND` record.
    landscape: Option<Landscape>,

    /// The preferred entry pose, when a marker supplied one.
    spawn: Option<Spawn>,
}

impl Cell {
    /// Builds a cell from its form, definition and worldspace.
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

    /// Returns the cell's form header.
    #[must_use]
    pub const fn form(&self) -> FormHandle {
        self.form
    }

    /// Returns the containing worldspace.
    #[must_use]
    pub const fn worldspace(&self) -> Option<FormHandle> {
        self.worldspace
    }

    /// Returns the decoded cell definition.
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

    /// Returns the references in load order.
    #[must_use]
    pub fn references(&self) -> &[ReferenceHandle] {
        &self.references
    }

    /// Replaces the decoded cell definition.
    pub(crate) fn set_data(&mut self, data: CellData) {
        self.data = data;
    }

    /// Replaces the containing worldspace.
    pub(crate) fn set_worldspace(&mut self, worldspace: Option<FormHandle>) {
        self.worldspace = worldspace;
    }

    /// Returns the cell's preferred entry pose.
    #[must_use]
    pub const fn spawn(&self) -> Option<Spawn> {
        self.spawn
    }

    /// Replaces the cell's preferred entry pose.
    pub(crate) fn set_spawn(&mut self, spawn: Spawn) {
        self.spawn = Some(spawn);
    }

    /// Returns the cell's decoded landscape.
    #[must_use]
    pub const fn landscape(&self) -> Option<&Landscape> {
        self.landscape.as_ref()
    }

    /// Replaces the cell's decoded landscape.
    pub(crate) fn set_landscape(&mut self, landscape: Landscape) {
        self.landscape = Some(landscape);
    }

    /// Adds one reference to the ordered list.
    pub(crate) fn push(&mut self, reference: ReferenceHandle) {
        self.references.push(reference);
    }

    /// Removes one reference from the ordered list.
    pub(crate) fn remove(&mut self, reference: ReferenceHandle) {
        self.references.retain(|entry| *entry != reference);
    }
}
