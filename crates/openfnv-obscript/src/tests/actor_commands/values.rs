//! Actor-value and health command tests.

use openfnv_core::FormId;
use openfnv_data::ActorValue;
use openfnv_test_support::script::{integer_arg as integer, ref_arg, z_number};

use super::fixture::{A, PLAYER, RefIndex, fixture, value_arg};

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-3, "{actual} != {expected}");
}

#[test]
fn reads_base_and_modified_actor_values() {
    let mut fixture = fixture();
    let cases = [
        (ActorValue::Barter, 25.0),
        (ActorValue::Guns, 30.0),
        (ActorValue::Strength, 6.0),
        (ActorValue::Luck, 7.0),
        (ActorValue::Health, 200.0),
        (ActorValue::Fatigue, 100.0),
        (ActorValue::SpeedMult, 100.0),
    ];

    for (value, expected) in cases {
        assert_close(fixture.value(A, value), expected);
        assert_close(fixture.base_value(A, value), expected);
        assert_close(fixture.perfect_value(A, value), expected);
    }

    assert_close(fixture.value(PLAYER, ActorValue::Health), 100.0);
    assert_close(fixture.base_value(PLAYER, ActorValue::Luck), 5.0);
}

#[test]
fn sets_mods_and_forces_actor_values() {
    let mut fixture = fixture();
    let guns = || value_arg(ActorValue::Guns);

    fixture.assert_call(0x00f, Some(A), &[guns(), integer(50)], 0.0);
    assert_close(fixture.value(A, ActorValue::Guns), 50.0);
    assert_close(fixture.base_value(A, ActorValue::Guns), 50.0);

    fixture.assert_call(0x010, Some(A), &[guns(), integer(10)], 0.0);
    assert_close(fixture.value(A, ActorValue::Guns), 60.0);
    assert_close(fixture.perfect_value(A, ActorValue::Guns), 60.0);

    fixture.assert_call(0x10e, Some(A), &[guns(), integer(40)], 0.0);
    assert_close(fixture.value(A, ActorValue::Guns), 40.0);
}

#[test]
fn damages_and_restores_actor_values() {
    let mut fixture = fixture();
    let health = || value_arg(ActorValue::Health);

    fixture.assert_call(0x181, Some(A), &[health(), z_number(50.0)], 0.0);
    assert_close(fixture.value(A, ActorValue::Health), 150.0);
    assert_close(fixture.eval(0x1af, A), 75.0);

    fixture.assert_call(0x182, Some(A), &[health(), z_number(50.0)], 0.0);
    assert_close(fixture.value(A, ActorValue::Health), 200.0);
    assert_close(fixture.eval(0x1af, A), 100.0);

    fixture.assert_call(
        0x00f,
        Some(A),
        &[value_arg(ActorValue::Karma), integer(99)],
        0.0,
    );
    assert_close(fixture.value(A, ActorValue::Karma), 0.0);
}

#[test]
fn resets_health_and_levels_actors() {
    let mut fixture = fixture();
    let limb = || value_arg(ActorValue::LeftAttackCondition);

    fixture.assert_call(0x181, Some(A), &[limb(), z_number(30.0)], 0.0);
    fixture.assert_call(
        0x181,
        Some(A),
        &[value_arg(ActorValue::Health), z_number(60.0)],
        0.0,
    );
    fixture.eval(0x150, A);
    assert_close(fixture.value(A, ActorValue::LeftAttackCondition), 100.0);
    assert_close(fixture.eval(0x1af, A), 100.0);

    assert_close(fixture.eval(0x050, A), 5.0);
    fixture.assert_call(0x133, Some(A), &[integer(9)], 0.0);
    assert_close(fixture.eval(0x050, A), 9.0);
    fixture.view.player_level = 1000;
    fixture.assert_call(
        0x133,
        Some(A),
        &[integer(2), integer(1), integer(1), integer(5)],
        0.0,
    );
    assert_close(fixture.eval(0x050, A), 2.0);
    assert_close(fixture.eval(0x050, PLAYER), 1.0);
}

#[test]
fn applies_spawn_health_percentage_to_spawned_actor() {
    let mut fixture = fixture();
    let result = fixture.call(0x1bd, Some(A), &[ref_arg(RefIndex::NPC), z_number(50.0)]);
    let spawned = FormId::from_raw(result.to_bits() as u32);

    assert_close(fixture.eval(0x1af, spawned), 50.0);
    assert_close(fixture.value(spawned, ActorValue::Health), 100.0);
}

#[test]
fn modifies_player_skills_and_attributes() {
    let mut fixture = fixture();

    fixture.assert_call(
        0x10f,
        None,
        &[value_arg(ActorValue::Guns), integer(10)],
        0.0,
    );
    assert_close(fixture.value(PLAYER, ActorValue::Guns), 10.0);
    fixture.assert_call(
        0x0d4,
        None,
        &[value_arg(ActorValue::Science), integer(5)],
        0.0,
    );
    fixture.assert_call(0x110, None, &[value_arg(ActorValue::Luck), integer(2)], 0.0);
    assert_close(fixture.value(PLAYER, ActorValue::Luck), 7.0);
}
