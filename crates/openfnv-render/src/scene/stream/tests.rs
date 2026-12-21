use super::*;
use crate::material::world::WorldMaterial;
use crate::scene::fade::AlphaFade;
use openfnv_core::FormId;

#[test]
fn visible_cells_report_only_current_cell_chunks() {
    let mut stream = SceneStream::default();
    let cell = FormId::from_raw(0x900);
    let reference = FormId::from_raw(0xa00);

    stream.insert_chunk_for_test(ChunkKey::Cell {
        cell,
        terrain: crate::scene::chunk::TerrainDigest::new(1),
    });
    stream.insert_chunk_for_test(ChunkKey::Reference { reference });

    assert_eq!(stream.visible_cell_forms().collect::<Vec<_>>(), vec![cell]);
}

/// Advances chunk handover fades in a test app.
fn advance_chunk_fades(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut stream: ResMut<SceneStream>,
) {
    stream
        .chunks
        .update_fades(&mut commands, time.delta_secs(), &mut materials);
}

/// Builds an opaque world material starting at zero chunk fade.
fn fading_world_material() -> WorldMaterial {
    let mut material = WorldMaterial::new(
        bevy::pbr::StandardMaterial::default(),
        crate::material::world::WorldAlphaPolicy {
            behavior: crate::material::world::WorldAlphaBehavior {
                blend: false,
                alpha_test: None,
            },
            coverage: crate::material::world::CoverageMode::Off,
        },
    );

    material.set_chunk_fade_alpha(0.0);

    material
}

/// Builds a test app with one chunk fading into the scene window.
fn fading_chunk_app() -> (App, Entity, Handle<WorldMaterial>, FormId, ChunkKey) {
    let mut app = App::new();

    app.init_resource::<Time>()
        .insert_resource(Assets::<WorldMaterial>::default())
        .add_systems(Update, advance_chunk_fades);

    let material = app
        .world_mut()
        .resource_mut::<Assets<WorldMaterial>>()
        .add(fading_world_material());

    let root = app
        .world_mut()
        .spawn((Transform::IDENTITY, Visibility::Visible))
        .id();
    let cell = FormId::from_raw(0x900);
    let key = ChunkKey::Cell {
        cell,
        terrain: crate::scene::chunk::TerrainDigest::new(0),
    };
    let mut chunk = SpawnedChunk {
        key,
        root: crate::scene::spawn::ChunkRoot::new(root),
        entities: Vec::new(),
        meshes: Vec::new(),
        materials: vec![SpawnedMaterial::World {
            handle: material.clone(),
        }],
        images: Vec::new(),
        fade: AlphaFade::hidden(),
    };

    chunk.fade.set_target(1.0);

    let mut stream = SceneStream::default();

    stream.chunks.current.insert(key, chunk);
    app.insert_resource(stream);

    (app, root, material, cell, key)
}

/// Advances the test app's clock by some seconds.
fn advance_time(app: &mut App, seconds: f32) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(seconds));
}

#[test]
fn fades_chunks_in_under_the_object_lod_underlay() {
    let (mut app, _root, material, cell, _key) = fading_chunk_app();

    advance_time(&mut app, 0.1);
    app.update();

    let alpha = app
        .world()
        .resource::<Assets<WorldMaterial>>()
        .get(material.id())
        .expect("material")
        .chunk_fade_alpha();

    assert!(alpha > 0.0 && alpha < 1.0, "fade-in alpha {alpha}");
    assert_eq!(
        app.world()
            .resource::<SceneStream>()
            .visible_cell_forms()
            .count(),
        0,
        "fading-in cells must keep their object LOD underlay visible"
    );

    advance_time(&mut app, 0.3);
    app.update();

    assert_eq!(
        app.world()
            .resource::<SceneStream>()
            .visible_cell_forms()
            .collect::<Vec<_>>(),
        vec![cell]
    );
}

#[test]
fn fades_chunks_out_over_the_object_lod_underlay() {
    let (mut app, root, _material, _cell, key) = fading_chunk_app();

    advance_time(&mut app, 0.4);
    app.update();

    {
        let mut stream = app.world_mut().resource_mut::<SceneStream>();
        let mut chunk = stream.chunks.current.remove(&key).expect("chunk");
        chunk.fade.set_target(0.0);
        stream.chunks.fading.push(chunk);
    }

    advance_time(&mut app, 0.1);
    app.update();

    assert_eq!(
        app.world()
            .resource::<SceneStream>()
            .visible_cell_forms()
            .count(),
        0,
        "fading-out cells must expose their object LOD underlay"
    );
    assert_eq!(
        app.world().entity(root).get::<Visibility>(),
        Some(&Visibility::Visible),
        "fading-out root must stay visible"
    );

    advance_time(&mut app, 0.5);
    app.update();

    assert_eq!(
        app.world().entity(root).get::<Visibility>(),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().resource::<SceneStream>().chunks.retiring.len(),
        1
    );
}
