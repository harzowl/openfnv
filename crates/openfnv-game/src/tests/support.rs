//! Shared session test support.

use openfnv_core::FormId;
use openfnv_world::World;

use crate::Session;

/// Builds a session over one synthetic cell for tests.
pub(crate) fn test_session(world: World, cell_id: FormId, cell_radius: i32) -> Session {
    Session::builder()
        .world(world)
        .cell_id(cell_id)
        .cell_radius(cell_radius)
        .build()
        .expect("session")
}
