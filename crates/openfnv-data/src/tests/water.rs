//! Cell and worldspace water-height decoding tests.

use super::fields;
use crate::{Cell, Worldspace};

#[test]
fn decodes_cell_water_height_and_inherit_sentinel() {
    let height = (-4200.0f32).to_le_bytes();
    let cell = Cell::decode(fields([(b"DATA", &[0x02]), (b"XCLW", &height)])).expect("cell");

    assert!(cell.has_water());
    assert_eq!(cell.water_height, Some(-4200.0));

    let inherit = f32::MAX.to_le_bytes();
    let inherited = Cell::decode(fields([(b"DATA", &[0x02]), (b"XCLW", &inherit)])).expect("cell");

    assert!(inherited.has_water());
    assert_eq!(inherited.water_height, None);

    let dry = Cell::decode(fields([(b"XCLW", &height)])).expect("cell");

    assert!(!dry.has_water());
    assert_eq!(dry.water_height, None);
}

#[test]
fn decodes_worldspace_default_water_height() {
    let heights = [12.0f32, -2300.0].map(f32::to_le_bytes).concat();
    let world = Worldspace::decode(fields([(b"NAMD", &heights)])).expect("worldspace");

    assert_eq!(world.default_water_height, -2300.0);
    assert_eq!(
        Worldspace::decode(fields([]))
            .expect("worldspace")
            .default_water_height,
        0.0
    );
}
