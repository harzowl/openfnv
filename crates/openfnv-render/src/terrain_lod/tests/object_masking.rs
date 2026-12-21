//! Distant-object segment masking against visible full-detail scene chunks.

use bevy::prelude::App;
use openfnv_core::FormId;

use super::retail::{goodsprings_app_with_scene, tower_block_key, wait_for_tower_block};
use crate::SessionHost;
use crate::scene::stream::SceneStream;
use crate::terrain_lod::objects::{CellCoordinate, ObjectBlockKey};
use crate::terrain_lod::stream::{ObjectBlockSegments, ObjectLodStream};

/// Resolves the exterior cell FormID at a grid coordinate in the session.
fn grid_cell_form(app: &App, x: i32, y: i32) -> Option<FormId> {
    let host = app.world().resource::<SessionHost>();
    let session = host.session.as_ref()?;

    session.with_world(|world| {
        let center = world.cell(session.cell())?;
        let worldspace = center.worldspace()?;
        let cell = world.cell_in_grid(worldspace, x, y)?;

        world
            .form_data(world.cell(cell)?.form())
            .map(openfnv_world::Form::id)
    })
}

/// Reads one block's segment visibility from the app.
fn tower_segments(app: &App, key: ObjectBlockKey) -> ObjectBlockSegments {
    app.world()
        .resource::<ObjectLodStream>()
        .block_segments(key)
        .expect("tower block segments")
}

/// Returns whether one segment cell is currently shown.
fn segment_visible(segments: &ObjectBlockSegments, cell: CellCoordinate) -> bool {
    segments
        .iter()
        .find(|segment| segment.cell == Some(cell))
        .is_some_and(|segment| segment.visible)
}

#[test]
fn hides_object_segments_only_after_scene_chunks_are_visible() {
    let Some((mut app, root_id)) = goodsprings_app_with_scene(true) else {
        return;
    };
    let key = tower_block_key(root_id);
    wait_for_tower_block(&mut app, key);

    let segments = tower_segments(&app, key);
    assert!(
        segment_visible(&segments, CellCoordinate::new(-16, 0)),
        "loaded-window segment must stay visible before its scene chunk spawns"
    );

    let cell = grid_cell_form(&app, -16, 0).expect("cell at grid (-16, 0)");
    app.world_mut()
        .resource_mut::<SceneStream>()
        .insert_visible_cell_for_test(cell);
    app.update();

    let segments = tower_segments(&app, key);
    assert!(
        !segment_visible(&segments, CellCoordinate::new(-16, 0)),
        "segment must hide once its scene chunk is visible"
    );
    assert!(
        segment_visible(&segments, CellCoordinate::new(-16, 3)),
        "unloaded cells must keep their object segments visible"
    );

    app.world_mut()
        .resource_mut::<SceneStream>()
        .remove_visible_cell_for_test(cell);
    app.update();

    let segments = tower_segments(&app, key);
    assert!(
        segment_visible(&segments, CellCoordinate::new(-16, 0)),
        "segment must return when the scene chunk leaves"
    );
}
