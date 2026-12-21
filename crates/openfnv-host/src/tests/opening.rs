//! Retail opening scene collision and traversal checks.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position, Radians, Seconds};
use openfnv_data::Rotation;
use openfnv_formats_esm::PluginSet;
use openfnv_game::{Input, OpeningModal};
use openfnv_models::{ModelCache, WorldPlacementExt};
use openfnv_world::World;

use super::*;

/// Polls the collision worker until its first prepared world arrives.
fn wait_for_collision(
    service: &mut crate::collision_service::CollisionService,
    cell: FormId,
) -> openfnv_physics::PhysicsWorld {
    let deadline = Instant::now() + Duration::from_secs(60);

    while Instant::now() < deadline {
        if let Some(prepared) = service.poll() {
            assert_eq!(prepared.cell, cell);
            assert_eq!(prepared.radius(), 0);

            return prepared.into_result().expect("prepared physics");
        }

        std::thread::sleep(Duration::from_millis(20));
    }

    panic!("collision worker timed out");
}

/// Opens one retail plugin into a fresh world.
fn load_retail_world(path: &std::path::Path) -> Option<World> {
    let set = PluginSet::open([path.to_path_buf()]).ok()?;
    let mut world = World::default();

    openfnv_loader::LoadStats::load_set(&set, &mut world).ok()?;

    Some(world)
}

/// Builds the retail Doc Mitchell house physics and a matching fresh session.
fn doc_house_session_with_collision() -> Option<(Session, FormId)> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let data_dir = path.parent().map(PathBuf::from)?;
    let cell = FormId::from_raw(0x0010_3df9);
    let collision_world = load_retail_world(&path)?;
    let assets = AssetSource::open(data_dir).ok()?;
    let mut service = crate::collision_service::CollisionService::builder()
        .assets(Arc::new(assets))
        .world(Arc::new(RwLock::new(collision_world)))
        .models(Arc::new(ModelCache::default()))
        .build()
        .expect("collision service");
    service.request(cell, 0);

    let physics = wait_for_collision(&mut service, cell);
    let session_world = load_retail_world(&path)?;
    let mut session = Session::builder()
        .world(session_world)
        .cell_id(cell)
        .cell_radius(0)
        .build()
        .ok()?;

    assert!(session.replace_physics(physics, cell));

    Some((session, cell))
}

/// Turns the player to face decreasing X.
fn face_west(session: &mut Session) {
    let start_yaw = session.pose().expect("pose").transform.rotation.yaw;
    let delta = std::f32::consts::FRAC_PI_2 - start_yaw;
    let delta =
        (delta + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    session.step(
        Input {
            look: Rotation::yaw(Radians::new(delta)),
            ..Input::default()
        },
        Seconds::new(0.0),
    );
}

#[test]
fn doc_house_living_room_doorway_is_walkable() {
    let Some((mut session, _cell)) = doc_house_session_with_collision() else {
        return;
    };

    face_west(&mut session);
    session.teleport_player_to(Position::new(2050.0, 1830.0, 7360.0));

    for _ in 0..30 {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));
    }

    let start = session.pose().expect("pose").transform.position;

    for _ in 0..120 {
        session.step(
            Input {
                controls: openfnv_game::InputControls {
                    forward: 1.0,
                    ..openfnv_game::InputControls::default()
                },
                ..Input::default()
            },
            Seconds::new(1.0 / 60.0),
        );
    }

    let end = session.pose().expect("pose").transform.position;

    assert!(start.x > 2000.0, "start {start:?}");
    assert!(end.x < 1900.0, "doorway blocked: end {end:?}");
    assert!(
        (end.y - start.y).abs() < 25.0,
        "deflected sideways: {end:?}"
    );
    assert!((end.z - start.z).abs() < 5.0, "floor changed: {end:?}");
}

/// Advances a fresh opening session to the first spoken dialogue line.
fn first_opening_dialogue(
    session: &mut Session,
) -> Option<(String, openfnv_game::DialogueVoiceAsset)> {
    assert!(session.start_opening());

    for _ in 0..1200 {
        if let Some(line) = session.active_dialogue_line() {
            return Some((
                session.dialogue_speaker_name(line),
                session.active_dialogue_voice_asset()?,
            ));
        }

        if matches!(session.opening_modal(), Some(OpeningModal::Message { .. })) {
            session.confirm_opening_message(None);
        }

        if session.dialogue_menu_open() {
            session.choose_dialogue_topic(0);
        }

        session.step(Input::default(), Seconds::new(1.0 / 60.0));
    }

    None
}

/// Loads the retail world and archive source shared by presentation tests.
fn load_retail_world_and_assets() -> Option<(World, AssetSource)> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let world = load_retail_world(&path)?;
    let assets = AssetSource::open(path.parent()?).ok()?;

    Some((world, assets))
}

/// Returns the peak phoneme and modifier weights across a lip clip.
fn lip_peaks(lip: &openfnv_game::LipSync) -> (f32, f32) {
    let mut peak_phoneme = 0.0f32;
    let mut peak_modifier = 0.0f32;

    for frame in 0..lip.frame_count() {
        let weights = lip.weights_at(Seconds::new(frame as f32 / 30.0));

        for weight in weights.phonemes() {
            peak_phoneme = peak_phoneme.max(*weight);
        }

        for weight in weights.modifiers() {
            peak_modifier = peak_modifier.max(*weight);
        }
    }

    (peak_phoneme, peak_modifier)
}

/// Checks the dialogue camera framing and voice and lip paths for Doc's first line.
fn assert_doc_dialogue_presentation(session: &Session, asset: &openfnv_game::DialogueVoiceAsset) {
    let camera = session.dialogue_camera().expect("dialogue camera");
    let doc = session
        .opening_reference_position("DocMitchellREF")
        .expect("Doc position");
    let planar = ((camera.eye.x - doc.x).powi(2) + (camera.eye.y - doc.y).powi(2)).sqrt();

    assert!(planar > 100.0, "dialogue camera too close: {planar}");
    assert!(
        camera.target.z > doc.z + 90.0 && camera.eye.z > camera.target.z,
        "camera {:?} speaker {:?}",
        camera,
        doc
    );
    assert!(
        asset
            .voice_path
            .starts_with(r"sound\voice\falloutnv.esm\maleuniquedocmitchell\vcg01_"),
        "{}",
        asset.voice_path
    );
    assert!(asset.voice_path.ends_with(".ogg"));
    assert!(asset.lip_path.ends_with(".lip"));
}

#[test]
fn opening_dialogue_resolves_and_decodes_retail_voice_and_lip_assets() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let cell = FormId::from_raw(0x0010_3df9);
    let mut session = crate::tests::session_for(world, cell, 0);
    let (speaker, asset) =
        first_opening_dialogue(&mut session).expect("first Doc Mitchell dialogue line");

    assert_eq!(speaker, "Doc Mitchell");
    assert_doc_dialogue_presentation(&session, &asset);

    let voice = assets
        .read_archive_path(&asset.voice_path)
        .expect("voice bytes");
    let lip = assets
        .read_archive_path(&asset.lip_path)
        .expect("lip bytes");
    let mut audio = openfnv_audio::AudioHost::null();

    audio
        .play_voice_bytes(&voice)
        .expect("decode retail voice clip");

    assert_eq!(audio.active_voices(), 1);

    let lip = openfnv_game::LipSync::decode(&lip).expect("decode lip");
    let (peak_phoneme, peak_modifier) = lip_peaks(&lip);

    assert!(lip.frame_count() > 30, "{}", lip.frame_count());
    assert!(peak_phoneme > 0.5, "{peak_phoneme}");
    assert!(peak_modifier > 0.0, "{peak_modifier}");
}

/// Loads the retail world and Doc's composed actor placements.
fn doc_actor_fixture() -> Option<(World, AssetSource, f32, Vec<openfnv_models::ModelPlacement>)> {
    let (world, assets) = load_retail_world_and_assets()?;
    let doc = world.reference_by_editor_id("DocMitchellREF")?;
    let handle = world
        .form(doc)
        .and_then(|form| world.reference_by_form(form))?;
    let reference = world.reference(handle)?;
    let reference_z = reference.data().transform.position.z;
    let mut placements = Vec::new();

    world.reference_placements(reference, &mut placements);

    Some((world, assets, reference_z, placements))
}

#[test]
fn doc_actor_extracts_parseable_race_render_parts() {
    let Some((world, assets, _reference_z, placements)) = doc_actor_fixture() else {
        return;
    };
    let models = ModelCache::default();
    let names: Vec<String> = placements
        .iter()
        .map(|placement| placement.model.path.to_ascii_lowercase())
        .collect();
    let doc = world.reference_by_editor_id("DocMitchellREF").expect("Doc");
    let doc_base = world.reference_actor(doc).expect("Doc actor base");

    assert!(names.iter().any(|name| name.contains("head")), "{names:?}");
    assert!(
        names.iter().any(|name| name.contains("upperbody")),
        "{names:?}"
    );
    assert!(
        names.iter().filter(|name| name.contains("hand")).count() >= 2,
        "{names:?}"
    );
    assert!(names.iter().any(|name| name.contains("mouth")), "{names:?}");
    assert!(
        names.iter().filter(|name| name.contains("eye")).count() >= 2,
        "{names:?}"
    );
    assert!(
        names.iter().any(|name| name.contains("hairbase")),
        "{names:?}"
    );
    assert!(doc_base.attachments.hair.is_some());
    assert!(doc_base.attachments.eyes.is_some());

    for placement in &placements {
        let model = models
            .model(&assets, placement.model.path())
            .unwrap_or_else(|| panic!("missing actor model {}", placement.model.path()));
        let scene = model.scene().expect("actor model scene");
        assert!(!scene.meshes.is_empty(), "{}", placement.model.path());
    }
}

#[test]
fn doc_mouth_attaches_to_the_head_bone() {
    let Some((_world, assets, reference_z, placements)) = doc_actor_fixture() else {
        return;
    };
    let models = ModelCache::default();
    let mouth = placements
        .iter()
        .find(|placement| placement.model.path.to_ascii_lowercase().contains("mouth"))
        .expect("mouth placement");
    let attachment = mouth
        .bone_attachment
        .as_ref()
        .expect("mouth bone attachment");
    let head = models
        .model(&assets, &attachment.model)
        .expect("head model");
    let bone = head
        .node_matrix(&attachment.bone)
        .expect("head bone matrix");
    let mouth_model = models
        .model(&assets, &mouth.model.path)
        .expect("mouth model");
    let mesh = &mouth_model.scene().expect("mouth scene").meshes[0];
    let world = mouth.transform.multiply(bone).multiply(&mesh.world);
    let z = |position: &openfnv_core::Position| world.transform_point(*position).z - reference_z;
    let min_z = mesh
        .geometry
        .positions
        .iter()
        .map(z)
        .fold(f32::INFINITY, f32::min);
    let max_z = mesh
        .geometry
        .positions
        .iter()
        .map(z)
        .fold(f32::NEG_INFINITY, f32::max);

    assert!(min_z > 105.0 && max_z < 130.0, "mouth z {min_z}..{max_z}");
}
