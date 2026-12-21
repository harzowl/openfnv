//! Camera projection settings and scene far-distance tests.

use openfnv_core::FormId;
use openfnv_data::{ByteRgba, Cell as CellData, CellGrid, CellLighting, RecordKind};
use openfnv_world::World;

use super::{add_game_setting, flat_landscape, streaming_world, test_session, world};

fn interior_world() -> (World, FormId) {
    let mut world = World::new();
    let color = ByteRgba {
        red: 0,
        green: 0,
        blue: 0,
        alpha: 0,
    };
    let form = world
        .add_form(FormId::from_raw(0x920), RecordKind::Cell, 0)
        .expect("cell form");
    let cell = world
        .add_cell(
            form,
            CellData {
                grid: Some(CellGrid { x: 0, y: 0 }),
                lighting: Some(CellLighting {
                    ambient: color,
                    directional: color,
                    fog: color,
                    fog_planes: openfnv_data::CellFogPlanes {
                        fog_near: 0.0,
                        fog_far: 0.0,
                        fog_clip: 12_345.0,
                        fog_power: 1.0,
                    },
                    directional_light: openfnv_data::CellDirectionalLight {
                        directional_xy: 0,
                        directional_z: 0,
                        directional_fade: 1.0,
                    },
                }),
                ..CellData::default()
            },
            None,
        )
        .expect("cell");
    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");
    add_game_setting(&mut world, 0x930, "fDefaultWorldFOV", 90.0);
    add_game_setting(&mut world, 0x931, "fNearDistance", 7.0);

    (world, FormId::from_raw(0x920))
}

#[test]
fn camera_projection_follows_the_retail_settings_and_scene_far_distance() {
    let (world, _) = world();
    let interior = test_session(world, FormId::from_raw(0x900), 0);
    assert_eq!(interior.camera_far(), 163_840.0);
    assert_eq!(interior.camera_near(), 5.0);
    assert_eq!(interior.camera_fov_degrees(), 75.0);

    let (world, cell) = interior_world();
    let interior = test_session(world, cell, 0);
    assert_eq!(interior.camera_far(), 12_345.0);
    assert_eq!(interior.camera_near(), 7.0);
    assert_eq!(interior.camera_fov_degrees(), 90.0);

    let (mut world, start, _) = streaming_world();
    add_game_setting(&mut world, 0x932, "fNoLODFarDistanceMin", 1_000.0);
    add_game_setting(&mut world, 0x933, "fNoLODFarDistanceMax", 8_000.0);
    add_game_setting(&mut world, 0x934, "fNoLODFarDistancePct", 0.5);

    let exterior = test_session(world, start, 0);
    assert_eq!(exterior.camera_far(), 4_500.0);
}
