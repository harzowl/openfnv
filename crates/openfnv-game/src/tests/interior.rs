//! Interior session startup checks.

use openfnv_core::FormId;
use openfnv_data::Cell as CellData;
use openfnv_data::RecordKind;
use openfnv_world::World;

use crate::Session;

#[test]
fn starts_an_interior_without_landscape_or_grid() {
    let id = FormId::from_raw(0x940);
    let mut world = World::new();
    let form = world.add_form(id, RecordKind::Cell, 0).expect("cell form");
    world
        .add_cell(form, CellData::default(), None)
        .expect("interior cell");

    let session = Session::new(world, id, 2).expect("interior session");
    let pose = session.pose().expect("pose");

    assert_eq!(pose.cell, id);
    assert_eq!(session.camera_far(), 163_840.0);
}
