//! Region lookup by world position.

use openfnv_data::{RecordKind, Region, RegionPoint, RegionShape};

use crate::World;

use super::{add, id};

#[test]
fn finds_the_highest_weight_region_containing_a_point() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    let region_form = add(&mut world, 0x801, RecordKind::Region);
    let shape = RegionShape {
        edge_falloff: 0,
        points: vec![
            RegionPoint { x: 0.0, y: 0.0 },
            RegionPoint { x: 10.0, y: 0.0 },
            RegionPoint { x: 10.0, y: 10.0 },
            RegionPoint { x: 0.0, y: 10.0 },
        ],
    };
    world
        .set_region(
            region_form,
            Region {
                editor_id: Some("TestRegion".to_string()),
                worldspace: Some(id(0x800)),
                shapes: vec![shape],
                ..Region::default()
            },
        )
        .expect("region");

    let region = world.region_at(space, 5.0, 5.0).expect("inside region");

    assert_eq!(region.editor_id.as_deref(), Some("TestRegion"));
    assert!(world.region_at(space, 20.0, 5.0).is_none());
}
