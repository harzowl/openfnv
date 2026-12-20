//! Walking actor facing, turn rate and arrival heading tests.

use openfnv_core::{Extents, FormId, Position, Seconds};

use super::{
    actor_position, furniture_scenario, run_frames, scenario, walking_session, wall_detour_session,
};
use crate::Session;

#[test]
fn actors_turn_at_the_retail_rate_and_face_arrival_heading() {
    let scenario = scenario(
        0x930,
        0x931,
        0x932,
        Position::new(0.0, 0.0, 0.0),
        Position::new(120.0, 120.0, 0.0),
        1.2,
    );
    let (mut session, actor, _, _) = walking_session(
        scenario,
        Position::new(60.0, 60.0, -10.0),
        Extents::new(500.0, 500.0, 10.0),
        &[],
    );

    session.update_ai_packages(Seconds::new(0.25));

    let yaw_after_quarter = actor_yaw(&session, actor);
    let expected_heading = (-120.0f32).atan2(120.0);

    assert!(
        (yaw_after_quarter - expected_heading).abs() > 0.2,
        "actor snapped instead of turning: {yaw_after_quarter}"
    );
    assert!(
        (yaw_after_quarter - expected_heading * 0.5).abs() < 0.05,
        "turn step did not match 90 degrees per second: {yaw_after_quarter}"
    );

    run_frames(&mut session, 600);

    let yaw = actor_yaw(&session, actor);
    assert!(
        (yaw - 1.2).abs() < 0.05,
        "actor did not settle at target heading: {yaw}"
    );
}

/// Returns an actor's current yaw.
fn actor_yaw(session: &Session, actor: FormId) -> f32 {
    session
        .actor_world_transform(actor)
        .expect("actor transform")
        .rotation
        .yaw
}

#[test]
fn actors_turn_between_route_segments_and_settle_on_arrival_heading() {
    let (mut session, actor, _, _) = wall_detour_session(0x960, 0x961, 0x962);
    let peak_yaw = walk_tracking_yaw(&mut session, actor, 900);

    assert!(session.actor_path(actor).len() > 1);
    assert!(
        peak_yaw > 0.4,
        "actor never turned along the route: {peak_yaw}"
    );
    assert!(
        actor_yaw(&session, actor).abs() < 0.05,
        "actor did not settle at target heading: {}",
        actor_yaw(&session, actor)
    );
}

/// Advances walking while tracking the largest absolute heading change.
fn walk_tracking_yaw(session: &mut Session, actor: FormId, frames: usize) -> f32 {
    let mut peak = 0.0f32;

    for _ in 0..frames {
        session.update_ai_packages(Seconds::new(1.0 / 60.0));
        peak = peak.max(actor_yaw(session, actor).abs());
    }

    peak
}

#[test]
fn furniture_pose_keeps_its_heading_and_location() {
    let scenario = furniture_scenario(
        0x940,
        0x941,
        0x942,
        0x943,
        (Position::new(0.0, 0.0, 0.0), 0.4),
        (Position::new(40.0, 0.0, 0.0), 1.3),
    );
    let (mut session, actor, target, _) = walking_session(
        scenario,
        Position::new(20.0, 0.0, -10.0),
        Extents::new(500.0, 500.0, 10.0),
        &[],
    );

    run_frames(&mut session, 120);

    let before = actor_position(&session, actor);
    let yaw_before = actor_yaw(&session, actor);
    run_frames(&mut session, 240);

    let after = actor_position(&session, actor);
    let yaw_after = actor_yaw(&session, actor);
    let package_target = session.actor_package_target(actor).expect("target");

    assert!((before.x - package_target.x).hypot(before.y - package_target.y) <= 16.0);
    assert!(
        (yaw_before - 1.3).abs() < 0.05,
        "furniture heading {yaw_before}"
    );
    assert!((before.x - after.x).abs() < 1.0e-3 && (before.y - after.y).abs() < 1.0e-3);
    assert!((yaw_before - yaw_after).abs() < 1.0e-3);
    assert_eq!(
        session.with_script_world(|script, _world, _view| script.current_furniture_ref(actor)),
        Some(Some(target))
    );
}
