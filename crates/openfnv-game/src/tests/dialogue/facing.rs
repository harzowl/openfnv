//! Dialogue speaker facing and constraint tests.

use openfnv_core::{Acceleration, Extents, FormId, Position, Seconds};
use openfnv_obscript::ScriptAction;
use openfnv_physics::PhysicsWorld;

use super::{PLAYER, dialogue_world, fixture_session};
use crate::tests::support::{add_furniture_target, add_reference_package, add_static_target};
use crate::{Input, Session};

#[test]
fn speaker_turns_toward_player_for_dialogue_when_standing() {
    let (mut session, ids) = fixture_session(0, true);

    session.start_conversation_with(ids.speaker, PLAYER, Some(ids.greeting));
    session.step(Input::default(), Seconds::new(0.016));

    assert_aligned(&session, ids.speaker, PLAYER);
}

/// Asserts one actor faces another in the X/Y plane.
fn assert_aligned(session: &Session, actor: FormId, target: FormId) {
    let source = session.actor_world_transform(actor).expect("actor");
    let target = session.actor_world_transform(target).expect("target");
    let dx = target.position.x - source.position.x;
    let dy = target.position.y - source.position.y;

    assert!((dx * dx + dy * dy).sqrt() > 1.0);

    let facing = (-source.rotation.yaw.sin(), source.rotation.yaw.cos());
    let length = dx.hypot(dy);
    let alignment = (facing.0 * dx + facing.1 * dy) / length;

    assert!(alignment > 0.99, "alignment {alignment}");
}

#[test]
fn seated_or_no_rotate_speakers_do_not_turn_for_dialogue() {
    let fixture = dialogue_world(0, true);
    let mut world = fixture.world;
    let furniture = add_furniture_target(
        &mut world,
        fixture.cell,
        0x930,
        0x931,
        Position::new(0.0, 100.0, 0.0),
        0.0,
    );
    let package_form = add_reference_package(&mut world, 0x932, furniture, 0);
    let mut session = Session::new(world, fixture.cell, 0).expect("session");

    session.handle_ai_action(&ScriptAction::AddScriptPackage {
        actor: fixture.speaker,
        package: package_form,
    });
    session.update_ai_packages(Seconds::new(0.1));
    assert!(!session.actor_is_moving(fixture.speaker));

    let before = session
        .actor_world_transform(fixture.speaker)
        .expect("speaker")
        .rotation;

    session.start_conversation_with(fixture.speaker, PLAYER, Some(fixture.greeting));
    session.update_ai_packages(Seconds::new(0.1));
    assert_rotation_unchanged(&session, fixture.speaker, before);
}

/// Asserts an actor's yaw and roll stayed within equality tolerance.
fn assert_rotation_unchanged(session: &Session, actor: FormId, before: openfnv_data::Rotation) {
    let after = session
        .actor_world_transform(actor)
        .expect("actor")
        .rotation;

    assert!((after.yaw - before.yaw).abs() < 1.0e-6);
    assert!((after.roll - before.roll).abs() < 1.0e-6);
}

#[test]
fn dialogue_does_not_override_a_walking_actor_heading() {
    let fixture = dialogue_world(0, true);
    let mut world = fixture.world;
    let target = add_static_target(
        &mut world,
        fixture.cell,
        0x950,
        0x951,
        Position::new(0.0, 400.0, 0.0),
        0.0,
    );
    let package = add_reference_package(&mut world, 0x952, target, 0);
    let (mut session, _) = floor_session(world, fixture.cell);

    session.handle_ai_action(&ScriptAction::AddScriptPackage {
        actor: fixture.speaker,
        package,
    });
    session.update_ai_packages(Seconds::new(0.1));
    session.start_conversation_with(fixture.speaker, PLAYER, Some(fixture.greeting));

    let before = actor_yaw(&session, fixture.speaker);
    session.update_ai_packages(Seconds::new(0.1));

    let after = actor_yaw(&session, fixture.speaker);

    assert!(
        (after - before).abs() < 0.25,
        "dialogue snapped a walking actor: before {before} after {after}"
    );
}

/// Builds a session with a flat floor and the player moved away.
fn floor_session(world: openfnv_world::World, cell: FormId) -> (Session, FormId) {
    let mut session = Session::new(world, cell, 0).expect("session");
    let mut physics = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -686.61));
    let hull = openfnv_test_support::box_hull(
        Position::new(0.0, 200.0, -10.0),
        Extents::new(500.0, 500.0, 10.0),
    );

    assert!(physics.add_static_convex_hull(&hull).is_some());
    assert!(session.replace_physics(physics, cell));
    session.teleport_player_to(Position::new(5000.0, 5000.0, 0.0));

    (session, cell)
}

/// Returns an actor's current yaw.
fn actor_yaw(session: &Session, actor: FormId) -> f32 {
    session
        .actor_world_transform(actor)
        .expect("actor")
        .rotation
        .yaw
}

#[test]
fn actor_base_no_rotate_flag_blocks_dialogue_facing() {
    let fixture = dialogue_world(0, true);
    let mut world = fixture.world;
    let base = world.reference_base(fixture.speaker).expect("speaker base");
    let handle = world.form(base).expect("base handle");
    let mut actor = world.actor_base_by_form(base).cloned().expect("actor base");

    actor.flags |= 0x4000_0000;
    world
        .set_actor_base(handle, actor)
        .expect("actor base data");

    let before = world
        .reference_transform(fixture.speaker)
        .expect("speaker transform")
        .rotation
        .yaw;
    let mut session = Session::new(world, fixture.cell, 0).expect("session");

    session.start_conversation_with(fixture.speaker, PLAYER, Some(fixture.greeting));
    session.update_ai_packages(Seconds::new(0.1));

    assert!((actor_yaw(&session, fixture.speaker) - before).abs() < f32::EPSILON);
}
