use super::*;
use crate::material::world::{CoverageMode, WorldAlphaPolicy, WorldMaterial};
use crate::terrain_lod::objects::{
    CellCoordinate, ObjectBlockDetail, PreparedMaterialIndex, PreparedObjectBlock,
    PreparedObjectMaterial, PreparedObjectSegment,
};
use crate::terrain_lod::tree::LodNodeKey;
use bevy::pbr::StandardMaterial;

/// Per-frame test target and loaded-cell inputs.
#[derive(Resource, Default)]
struct Driver {
    /// Optional target blocks submitted through `set_target`.
    target: Option<Vec<Arc<PreparedObjectBlock>>>,

    /// Optional loaded full-detail cells for visibility checks.
    loaded: Option<HashSet<CellCoordinate>>,
}

/// Streams one test frame through the object LOD state machine.
fn drive_stream(
    mut commands: Commands,
    time: Res<Time>,
    mut stream: ResMut<ObjectLodStream>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut driver: ResMut<Driver>,
) {
    if let Some(blocks) = driver.target.take() {
        stream.set_target(&mut commands, Some(FormId::from_raw(0x800)), blocks);
    }

    stream.spawn_pending(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        false,
    );
    stream.update_fades(time.delta_secs(), &mut materials);
    stream.update_visibility(&mut commands, driver.loaded.as_ref());
    stream.retire_pending(&mut commands, &mut meshes, &mut materials, &mut images);
}

/// Builds a headless app with the object LOD stream resources.
fn test_app() -> App {
    let mut app = App::new();

    app.insert_resource(ObjectLodStream::default())
        .insert_resource(Time::<()>::default())
        .insert_resource(Assets::<Mesh>::default())
        .insert_resource(Assets::<WorldMaterial>::default())
        .insert_resource(Assets::<Image>::default())
        .insert_resource(Driver::default())
        .add_systems(Update, drive_stream);

    app
}

/// Builds one test block key.
fn key(x: i16, high: bool) -> ObjectBlockKey {
    ObjectBlockKey {
        worldspace: FormId::from_raw(0x800),
        node: LodNodeKey { level: 4, x, y: 0 },
        detail: ObjectBlockDetail::new(high),
    }
}

/// Builds one default prepared material.
fn material() -> PreparedObjectMaterial {
    PreparedObjectMaterial {
        material: WorldMaterial::new(
            StandardMaterial::default(),
            WorldAlphaPolicy {
                behavior: crate::material::world::WorldAlphaBehavior {
                    blend: false,
                    alpha_test: None,
                },
                coverage: CoverageMode::Off,
            },
        ),
        image: None,
    }
}

/// Builds an empty test mesh for one prepared segment.
fn mesh() -> Mesh {
    crate::scene::assets::triangle_mesh_shell()
}

/// Builds one prepared block with segments covering the given cells.
fn block(key: ObjectBlockKey, cells: &[Option<CellCoordinate>]) -> Arc<PreparedObjectBlock> {
    Arc::new(PreparedObjectBlock {
        key,
        segments: cells
            .iter()
            .map(|cell| PreparedObjectSegment {
                cell: *cell,
                material: PreparedMaterialIndex::new(0),
                mesh: mesh(),
            })
            .collect(),
        materials: vec![material()],
    })
}

/// Submits a new target block list and runs one update.
fn set_target(app: &mut App, blocks: Vec<Arc<PreparedObjectBlock>>) {
    app.world_mut().resource_mut::<Driver>().target = Some(blocks);
    app.update();
}

/// Advances the app clock by a number of tenths of a second.
fn tick(app: &mut App, tenths: u64) {
    let step = std::time::Duration::from_millis(tenths * 100);
    app.world_mut().resource_mut::<Time>().advance_by(step);
}

/// Builds a test app holding one block covering the supplied cells.
fn block_app(block_key: ObjectBlockKey, cells: &[Option<CellCoordinate>]) -> App {
    let mut app = test_app();
    set_target(&mut app, vec![block(block_key, cells)]);

    app
}

/// Reads one block's segment visibility from the app.
fn segments(app: &App, key: ObjectBlockKey) -> Option<ObjectBlockSegments> {
    app.world()
        .resource::<ObjectLodStream>()
        .block_segments(key)
}

#[test]
fn keeps_leaving_blocks_until_replacement_target_is_ready() {
    let mut app = test_app();
    let old = key(0, false);
    let new = key(0, true);
    let extra = key(4, true);

    set_target(
        &mut app,
        vec![block(old, &[Some(CellCoordinate::new(0, 0))])],
    );
    assert!(
        app.world()
            .resource::<ObjectLodStream>()
            .current
            .contains_key(&old)
    );

    set_target(
        &mut app,
        vec![
            block(new, &[Some(CellCoordinate::new(0, 0))]),
            block(extra, &[Some(CellCoordinate::new(1, 0))]),
        ],
    );

    {
        let stream = app.world().resource::<ObjectLodStream>();
        assert!(stream.current.contains_key(&old), "old block vanished");
        assert!(stream.staged.contains_key(&new), "replacement not staged");
        assert!(!stream.current.contains_key(&new));
        assert!(stream.retiring.is_empty(), "old block retired early");
    }

    app.update();

    let stream = app.world().resource::<ObjectLodStream>();
    assert!(!stream.current.contains_key(&old));
    assert!(stream.current.contains_key(&new));
    assert!(stream.current.contains_key(&extra));
    assert!(stream.staged.is_empty());
}

/// Builds one expected segment cell and visibility record.
fn segment_state(cell: Option<CellCoordinate>, visible: bool) -> ObjectBlockSegment {
    ObjectBlockSegment { cell, visible }
}

#[test]
fn hides_segments_only_for_cells_reported_loaded() {
    let block_key = key(0, false);
    let mut app = block_app(
        block_key,
        &[
            Some(CellCoordinate::new(0, 0)),
            Some(CellCoordinate::new(1, 0)),
        ],
    );
    let zero = CellCoordinate::new(0, 0);
    let one = CellCoordinate::new(1, 0);
    let cases = [
        (
            None,
            Some(vec![
                segment_state(Some(zero), true),
                segment_state(Some(one), true),
            ]),
        ),
        (
            Some(HashSet::from([zero])),
            Some(vec![
                segment_state(Some(zero), false),
                segment_state(Some(one), true),
            ]),
        ),
        (
            Some(HashSet::from([one])),
            Some(vec![
                segment_state(Some(zero), true),
                segment_state(Some(one), false),
            ]),
        ),
    ];

    for (loaded, expected) in cases {
        app.world_mut().resource_mut::<Driver>().loaded = loaded;
        app.update();
        assert_eq!(segments(&app, block_key), expected);
    }
}

#[test]
fn spawns_and_fades_every_material_in_a_block() {
    let mut app = test_app();
    let block_key = key(0, false);
    let multi = Arc::new(PreparedObjectBlock {
        key: block_key,
        segments: vec![
            PreparedObjectSegment {
                cell: Some(CellCoordinate::new(0, 0)),
                material: PreparedMaterialIndex::new(0),
                mesh: mesh(),
            },
            PreparedObjectSegment {
                cell: Some(CellCoordinate::new(1, 0)),
                material: PreparedMaterialIndex::new(1),
                mesh: mesh(),
            },
        ],
        materials: vec![material(), material()],
    });

    set_target(&mut app, vec![multi]);
    tick(&mut app, 1);
    app.update();

    let stream = app.world().resource::<ObjectLodStream>();
    let handles = {
        let materials = app
            .world()
            .resource::<Assets<WorldMaterial>>()
            .iter()
            .map(|(id, material)| (id, material.fade_alpha()))
            .collect::<Vec<_>>();

        assert_eq!(stream.block_material_count(block_key), 2);
        assert!(stream.block_material(block_key).is_some());

        materials
    };

    assert_eq!(handles.len(), 2);
    assert!(
        handles
            .iter()
            .all(|(_, alpha)| *alpha > 0.0 && *alpha < 1.0),
        "{handles:?}"
    );
}

#[test]
fn fades_blocks_in_and_out_before_release() {
    let block_key = key(0, false);
    let mut app = block_app(block_key, &[Some(CellCoordinate::new(0, 0))]);

    tick(&mut app, 1);
    app.update();

    let alpha = app
        .world()
        .resource::<ObjectLodStream>()
        .block_fade_alpha(block_key)
        .expect("current block");
    assert!(alpha > 0.0 && alpha < 1.0, "block fade-in alpha {alpha}");

    app.world_mut().resource_mut::<Driver>().target = Some(Vec::new());
    tick(&mut app, 1);
    app.update();

    let stream = app.world().resource::<ObjectLodStream>();
    assert!(!stream.current.contains_key(&block_key));
    assert_eq!(stream.retiring_len(), 1, "block released before fade-out");

    for _ in 0..20 {
        tick(&mut app, 1);
        app.update();
    }

    assert_eq!(
        app.world().resource::<ObjectLodStream>().retiring_len(),
        0,
        "block stayed queued after fade-out"
    );
}
