use super::*;
use crate::terrain_lod::objects::{ObjectBlockDetail, ObjectBlockRequest};
use crate::terrain_lod::tree::LodNodeKey;

/// Builds one object block selection request.
fn block(x: i16, high: bool) -> ObjectBlockRequest {
    ObjectBlockRequest {
        node: LodNodeKey { level: 4, x, y: 0 },
        detail: ObjectBlockDetail::new(high),
    }
}

#[test]
fn same_blocks_ignores_nearest_first_reordering() {
    let left = [block(0, false), block(4, true)];
    let right = [block(4, true), block(0, false)];

    assert!(same_blocks(&left, &right));
    assert!(!same_blocks(&left, &[block(0, false)]));
    assert!(!same_blocks(&left, &[block(0, true), block(4, true)]));
}

/// Builds the selection key for one LOD toggle state at the Goodsprings view.
fn selection_key_for_view(view: LodView, lod: Lod) -> LodSelectionKey {
    selection_key(
        FormId::from_raw(0x800),
        openfnv_core::Position::new(view.x, view.y, 0.0),
        view.cell_x,
        view.cell_y,
        view.grid_size,
        lod,
    )
}

#[test]
fn lod_display_toggles_change_the_selection_inputs() {
    let lod = Lod::default();
    let settings = crate::terrain_lod::tests::wasteland_settings();
    let view = crate::terrain_lod::tests::goodsprings_view();
    let base = selection_key_for_view(view, lod);

    assert_eq!(
        selected_nodes(&settings, view, &lod),
        settings.select_nodes(view)
    );

    let hidden = Lod {
        terrain: openfnv_settings::LodTerrain {
            display_lod_land: false,
            ..lod.terrain
        },
        ..lod
    };
    assert!(selected_nodes(&settings, view, &hidden).is_empty());

    for changed in [
        hidden,
        Lod {
            terrain: openfnv_settings::LodTerrain {
                display_lod_buildings: false,
                ..lod.terrain
            },
            ..lod
        },
        Lod {
            terrain: openfnv_settings::LodTerrain {
                use_distant_object_blocks: false,
                ..lod.terrain
            },
            ..lod
        },
    ] {
        assert_ne!(base, selection_key_for_view(view, changed));
    }
}
