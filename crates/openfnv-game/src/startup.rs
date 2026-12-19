//! Deferred session construction after the main-menu world load.

use openfnv_core::{Extents, FormId};
use openfnv_loader::DeferredCells;
use openfnv_world::World;

use crate::Session;
use crate::error::Result;

/// Eagerly loaded plugin world waiting for New Game or Load to start a session.
///
/// The app creates this once at boot so the main menu can open without a cell,
/// physics world or renderer scene. Starting a session consumes the world and
/// deferred cell store; a menu session restart needs a fresh startup load.
pub struct StartupWorld {
    /// Eagerly indexed world with shared components and cell headers.
    world: World,

    /// Deferred reference and landscape payloads keyed by cell.
    cells: DeferredCells,

    /// Plugin load order recorded in saves written by the session.
    plugins: Vec<String>,

    /// Player skeleton bound half extents for the capsule.
    half_extents: Option<Extents>,
}

impl StartupWorld {
    /// Packs a loaded world, deferred cell store and plugin list for later start.
    #[must_use]
    pub fn new(
        world: World,
        cells: DeferredCells,
        plugins: Vec<String>,
        half_extents: Option<Extents>,
    ) -> Self {
        Self {
            world,
            cells,
            plugins,
            half_extents,
        }
    }

    /// Starts one session at an interior or exterior cell FormID.
    ///
    /// Materialises the cell window and script references needed at startup,
    /// starts the deferred-cell worker and records the plugin list in saves.
    pub fn start_session(self, cell: FormId, cell_radius: i32) -> Result<Session> {
        let Self {
            world,
            cells,
            plugins,
            half_extents,
        } = self;
        let mut session = Session::new_with_cells(world, cells, cell, cell_radius, half_extents)?;
        session.set_plugins(plugins);

        Ok(session)
    }
}
