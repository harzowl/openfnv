//! Precipitation sky-mode visibility tests.

use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, Named, RecordKind};

use crate::sky::SkyLook;

#[test]
fn precipitation_visibility_follows_sky_mode_flags() {
    let mut world = openfnv_world::World::new();
    let interior_form = world
        .add_form(FormId::from_raw(0x900), RecordKind::Cell, 0)
        .expect("form");
    let interior = world
        .add_cell(interior_form, CellData::default(), None)
        .expect("cell");
    let fake_form = world
        .add_form(FormId::from_raw(0x901), RecordKind::Cell, 0)
        .expect("form");
    let fake_data = CellData {
        named: Named {
            flags: 0x80,
            ..Named::default()
        },
        ..CellData::default()
    };
    let fake = world.add_cell(fake_form, fake_data, None).expect("cell");

    let interior_look = SkyLook::for_cell(&world, interior, 10.0).expect("interior look");
    let fake_look = SkyLook::for_cell(&world, fake, 10.0).expect("fake look");
    assert!(interior_look.mode.interior && !interior_look.mode.precipitation_visible);
    assert!(fake_look.mode.interior && fake_look.mode.precipitation_visible);
}
