//! Retail dialogue focus camera framing checks.

use openfnv_assets::AssetSource;
use openfnv_core::{Position, Seconds};
use openfnv_game::{DialogueCameraView, DialogueFocusTarget, Input, Session};
use openfnv_models::ModelCache;

use super::{doc_house_session_with_collision, load_retail_world_and_assets};

/// Builds a Doc Mitchell house session with collision and game assets.
fn doc_house_session_and_assets() -> Option<(Session, AssetSource)> {
    let (session, _cell) = doc_house_session_with_collision()?;
    let (_world, assets) = load_retail_world_and_assets()?;

    Some((session, assets))
}

/// Advances a session by a number of client frames.
fn step_frames(session: &mut Session, frames: usize) {
    for _ in 0..frames {
        session.step(Input::default(), Seconds::new(0.1));
    }
}

/// Returns the first frame's player eye position.
fn eye_of(session: &Session) -> Position {
    let pose = session.pose().expect("pose");

    Position::new(
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    )
}

/// Returns the distance between two world positions.
fn distance(left: Position, right: Position) -> f32 {
    let delta = left.offset_to(right);

    (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt()
}

/// Returns the cosine of the angle between the camera view and a target point.
fn view_alignment(camera: &DialogueCameraView, point: Position) -> f32 {
    let view = camera.eye.offset_to(camera.target);
    let want = camera.eye.offset_to(point);
    let dot = view.x * want.x + view.y * want.y + view.z * want.z;

    dot / (distance(camera.eye, camera.target) * distance(camera.eye, point))
}

/// Verifies the Doc head bound and returns the derived world focus target.
fn doc_focus_target(session: &Session, assets: &AssetSource) -> DialogueFocusTarget {
    let speaker = session.dialogue_focus_speaker().expect("focus speaker");
    let cache = ModelCache::default();
    let base = session
        .with_world(|world| world.reference_base(speaker))
        .expect("speaker base");
    let head = session
        .with_world(|world| openfnv_models::actor_base_head_focus(world, &cache, assets, base))
        .expect("head focus");

    assert!((100.0..130.0).contains(&head.center.z), "{:?}", head.center);
    assert!((10.0..30.0).contains(&head.radius), "{}", head.radius);

    let target = crate::opening::focus_target_for_speaker(session, assets, &cache, speaker)
        .expect("speaker focus target");
    let transform = session
        .actor_world_transform(speaker)
        .expect("speaker transform");
    let scale = session
        .with_world(|world| world.reference_base_scale(speaker))
        .unwrap_or(1.0);
    let rotated = transform
        .rotation
        .matrix()
        .apply_position(head.center.scaled(scale));
    let expected = Position::new(
        transform.position.x + rotated.x,
        transform.position.y + rotated.y,
        transform.position.z + rotated.z,
    );

    assert!(distance(target.center, expected) < 0.02);
    assert!((target.radius - head.radius * scale).abs() < 0.01);

    target
}

/// Checks the zoomed camera shot against the speaker bound and player eye.
fn assert_camera_on_target(session: &mut Session, target: DialogueFocusTarget) {
    let initial_eye = eye_of(session);
    let point = Position::new(target.center.x, target.center.y, target.center.z - 5.0);

    session.set_dialogue_focus_target(Some(target));
    step_frames(session, 16);

    let camera = session.dialogue_camera().expect("dialogue camera");
    let eye = eye_of(session);
    let expected_fov =
        ((3.2 * target.radius / distance(initial_eye, point)).atan() * 100.0).min(75.0);

    assert!(distance(camera.eye, eye) < 0.02);
    assert!(
        (camera.fov_degrees - expected_fov).abs() < 0.05,
        "fov {} vs {expected_fov}",
        camera.fov_degrees
    );
    assert!(
        view_alignment(&camera, point) > 0.9999,
        "camera did not turn to the speaker head"
    );
}

#[test]
fn doc_dialogue_camera_uses_skeleton_head_anchor_and_retail_framing() {
    let Some((mut session, assets)) = doc_house_session_and_assets() else {
        return;
    };
    let doc = session
        .with_world(|world| world.reference_by_editor_id("DocMitchellREF"))
        .expect("Doc reference");

    session.talk_to(doc);
    assert!(session.active_dialogue_line().is_some(), "player talk line");
    assert_eq!(session.dialogue_focus_speaker(), Some(doc));

    let target = doc_focus_target(&session, &assets);

    assert_camera_on_target(&mut session, target);

    session.set_dialogue_focus_target(None);
    assert!(session.dialogue_camera().is_none());
}

#[test]
fn scripted_opening_speech_does_not_take_over_the_camera() {
    let Some((mut session, assets)) = doc_house_session_and_assets() else {
        return;
    };
    let (_, asset) = super::first_opening_dialogue(&mut session).expect("first dialogue line");
    let line = session.active_dialogue_line().expect("active line").speaker;
    let cache = ModelCache::default();

    assert_eq!(session.dialogue_focus_speaker(), None);

    if let Some(target) = crate::opening::focus_target_for_speaker(&session, &assets, &cache, line)
    {
        session.set_dialogue_focus_target(Some(target));
    }

    step_frames(&mut session, 16);

    assert_eq!(session.dialogue_focus_speaker(), None);
    assert!(session.dialogue_camera().is_none());
    assert!(asset.voice_path.ends_with(".ogg"));
}
