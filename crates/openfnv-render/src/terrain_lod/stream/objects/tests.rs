use super::*;
use crate::material::world::{CoverageMode, WorldAlphaPolicy, WorldMaterial};
use crate::terrain_lod::objects::{PreparedObjectBlock, PreparedObjectSegment};
use crate::terrain_lod::tree::LodNodeKey;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::pbr::StandardMaterial;

/// Per-frame test target and loaded-cell inputs.
#[derive(Resource, Default)]
struct Driver {
    /// Optional target blocks submitted through `set_target`.
    target: Option<Vec<Arc<PreparedObjectBlock>>>,

    /// Optional loaded full-detail cells for visibility checks.
    loaded: Option<HashSet<(i32, i32)>>,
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
        high,
    }
}

/// Builds one prepared block with segments covering the given cells.
fn block(key: ObjectBlockKey, cells: &[Option<(i32, i32)>]) -> Arc<PreparedObjectBlock> {
    Arc::new(PreparedObjectBlock {
        key,
        segments: cells
            .iter()
            .map(|cell| PreparedObjectSegment {
                cell: *cell,
                mesh: Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                ),
            })
            .collect(),
        material: Some(WorldMaterial::new(
            StandardMaterial::default(),
            WorldAlphaPolicy {
                blend: false,
                alpha_test: None,
                coverage: CoverageMode::Off,
            },
        )),
        image: None,
    })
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

    app.world_mut().resource_mut::<Driver>().target = Some(vec![block(old, &[Some((0, 0))])]);
    app.update();
    assert!(
        app.world()
            .resource::<ObjectLodStream>()
            .current
            .contains_key(&old)
    );

    app.world_mut().resource_mut::<Driver>().target = Some(vec![
        block(new, &[Some((0, 0))]),
        block(extra, &[Some((1, 0))]),
    ]);
    app.update();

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

#[test]
fn hides_segments_only_for_cells_reported_loaded() {
    let mut app = test_app();
    let block_key = key(0, false);

    app.world_mut().resource_mut::<Driver>().target =
        Some(vec![block(block_key, &[Some((0, 0)), Some((1, 0))])]);
    app.update();

    let cases = [
        (None, Some(vec![(Some((0, 0)), true), (Some((1, 0)), true)])),
        (
            Some(HashSet::from([(0, 0)])),
            Some(vec![(Some((0, 0)), false), (Some((1, 0)), true)]),
        ),
        (
            Some(HashSet::from([(1, 0)])),
            Some(vec![(Some((0, 0)), true), (Some((1, 0)), false)]),
        ),
    ];

    for (loaded, expected) in cases {
        app.world_mut().resource_mut::<Driver>().loaded = loaded;
        app.update();
        assert_eq!(segments(&app, block_key), expected);
    }
}

#[test]
fn fades_blocks_in_and_out_before_release() {
    let mut app = test_app();
    let block_key = key(0, false);
    let time = |app: &mut App, seconds: f32| {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(seconds));
    };

    app.world_mut().resource_mut::<Driver>().target = Some(vec![block(block_key, &[Some((0, 0))])]);
    app.update();
    time(&mut app, 0.1);
    app.update();

    let alpha = app
        .world()
        .resource::<ObjectLodStream>()
        .block_fade_alpha(block_key)
        .expect("current block");
    assert!(alpha > 0.0 && alpha < 1.0, "block fade-in alpha {alpha}");

    app.world_mut().resource_mut::<Driver>().target = Some(Vec::new());
    time(&mut app, 0.1);
    app.update();

    let stream = app.world().resource::<ObjectLodStream>();
    assert!(!stream.current.contains_key(&block_key));
    assert_eq!(stream.retiring_len(), 1, "block released before fade-out");

    for _ in 0..20 {
        time(&mut app, 0.1);
        app.update();
    }

    assert_eq!(
        app.world().resource::<ObjectLodStream>().retiring_len(),
        0,
        "block stayed queued after fade-out"
    );
}
