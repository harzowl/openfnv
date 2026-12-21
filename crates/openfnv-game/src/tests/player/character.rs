//! Character tuning from actor bounds, settings and water depth.

use openfnv_core::Extents;

use super::super::{add_game_setting, jump_step, peak_over, settle, world};
use super::water::water_world;
use crate::Session;

#[test]
fn session_tuning_comes_from_gamemsts_and_skeleton_bounds() {
    let (mut world, id) = world();

    add_game_setting(&mut world, 0x940, "fMoveBaseSpeed", 50.0);
    add_game_setting(&mut world, 0x941, "fMoveRunMult", 2.0);
    add_game_setting(&mut world, 0x942, "fJumpHeightMin", 32.0);
    add_game_setting(&mut world, 0x943, "fJumpSwimmingMult", 3.5);

    let bound = Extents::new(20.0, 10.0, 50.0);
    let session = Session::builder()
        .world(world)
        .cell_id(id)
        .cell_radius(2)
        .half_extents(bound)
        .build()
        .expect("session");
    let pose = session.pose().expect("pose");

    assert!((pose.center_height - 50.0).abs() < 0.001);
    assert!((pose.eye_height - 70.0).abs() < 0.001);
    assert!((session.move_speed() - 100.0).abs() < 0.001);
}

fn water_session(water_height: f32) -> Session {
    let (world, id) = water_world(0x2, None, Some(water_height));

    crate::tests::test_session(world, id, 2)
}

fn jump_peak(session: &mut Session) -> f32 {
    settle(session);

    let ground = session.pose().expect("pose").transform.position.z;

    jump_step(session, 1.0 / 60.0);

    peak_over(session, ground, 90) - ground
}

#[test]
fn swimming_jump_uses_the_swimming_multiplier() {
    let mut dry = water_session(-100_000.0);
    let mut deep = water_session(100.0);
    let dry_peak = jump_peak(&mut dry);
    let deep_peak = jump_peak(&mut deep);

    // Deep water raises the controller into its swimming state, where the
    // jump height is multiplied by fJumpSwimmingMult (2 by default).
    assert!(deep_peak > dry_peak * 1.7, "{deep_peak} vs {dry_peak}");
}
