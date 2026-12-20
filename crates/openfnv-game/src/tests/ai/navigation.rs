//! Package route selection and approach radius tests.

use openfnv_core::{Extents, FormId, Position};

use super::{
    actor_position, run_frames, scenario_with_radius, walking_session, wall_detour_session,
};

#[test]
fn actors_navigate_around_obstacles_and_reach_the_target() {
    let (mut session, actor, target, _) = wall_detour_session(0x918, 0x919, 0x924);

    run_frames(&mut session, 900);

    let position = actor_position(&session, actor);
    let arrival = Position::new(0.0, 250.0, 0.0);

    assert!(
        (position.x - arrival.x).hypot(position.y - arrival.y) <= 20.0,
        "actor did not reach target around wall: {position:?}"
    );
    assert!(session.actor_path(actor).len() > 1);
    assert_eq!(target, FormId::from_raw(0x919));
}

#[test]
fn walking_actors_stop_at_the_package_approach_radius() {
    let scenario = scenario_with_radius(
        0x944,
        0x945,
        0x946,
        Position::new(0.0, 0.0, 0.0),
        Position::new(0.0, 200.0, 0.0),
        0.0,
        60,
    );
    let (mut session, actor, _, _) = walking_session(
        scenario,
        Position::new(0.0, 100.0, -10.0),
        Extents::new(400.0, 400.0, 10.0),
        &[],
    );

    run_frames(&mut session, 600);

    let position = actor_position(&session, actor);
    let distance = (200.0 - position.y).abs();

    assert!(!session.actor_is_moving(actor));
    assert!(
        (50.0..=61.0).contains(&distance),
        "actor did not stop at approach radius: {distance}"
    );
}
