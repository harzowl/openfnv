//! Essential, death, killer and resurrection command tests.

use openfnv_core::GameTime;
use openfnv_data::ActorValue;
use openfnv_test_support::script::{integer_arg as integer, ref_arg, z_number};

use super::fixture::{
    A, B, CREATURE_BASE, CREATURE_REF, NPC_A, PLAYER, RefIndex, fixture, value_arg,
};

#[test]
fn toggles_essential_flags_on_bases_and_references() {
    let mut fixture = fixture();

    assert_eq!(fixture.eval(0x162, A), 0.0);
    assert_eq!(fixture.eval(0x272, A), 0.0);
    fixture.call(0x003, None, &[ref_arg(RefIndex::NPC), integer(1)]);
    assert_eq!(fixture.eval(0x162, A), 1.0);
    assert_eq!(fixture.eval(0x272, A), 0.0);
    fixture.call(0x003, None, &[ref_arg(RefIndex::NPC), integer(0)]);
    assert_eq!(fixture.eval(0x162, A), 0.0);

    assert_eq!(fixture.eval(0x272, A), 0.0);
    fixture.call(0x273, Some(A), &[integer(1)]);
    assert_eq!(fixture.eval(0x272, A), 1.0);
    assert_eq!(fixture.eval(0x162, A), 1.0);
    fixture.call(0x273, Some(A), &[integer(0)]);
    assert_eq!(fixture.eval(0x272, A), 0.0);
    assert_eq!(fixture.eval(0x162, A), 0.0);
}

#[test]
fn kills_records_time_and_resurrects_actors() {
    let mut fixture = fixture();

    assert_eq!(fixture.eval(0x02e, A), 0.0);
    assert_eq!(fixture.eval(0x18d, A), -1.0);
    fixture.call(
        0x08b,
        Some(A),
        &[ref_arg(RefIndex::PLAYER), integer(-1), integer(-1)],
    );
    assert_eq!(fixture.eval(0x02e, A), 1.0);
    assert_eq!(fixture.call(0x054, None, &[ref_arg(RefIndex::NPC)]), 1.0);
    assert_eq!(fixture.eval(0x18d, A), 0.0);
    assert_eq!(
        fixture.call(0x199, Some(A), &[ref_arg(RefIndex::PLAYER)]),
        1.0
    );
    assert_eq!(
        fixture.call(0x19a, Some(A), &[ref_arg(RefIndex::KILLERLIST)]),
        1.0
    );

    fixture.view.game_time = GameTime::from_hours(12.5);

    let elapsed = fixture.eval(0x169, A);
    assert!((elapsed - 2.5).abs() < 1e-3, "{elapsed}");

    fixture.eval(0x08c, A);
    assert_eq!(fixture.eval(0x02e, A), 0.0);
    assert_eq!(fixture.call(0x054, None, &[ref_arg(RefIndex::NPC)]), 0.0);
    assert_eq!(fixture.eval(0x18d, A), -1.0);
    assert_eq!(
        fixture.call(0x00e, Some(A), &[value_arg(ActorValue::Health)]),
        200.0
    );
}

#[test]
fn damage_kills_and_killer_lists_resolve() {
    let mut fixture = fixture();

    fixture.call(
        0x181,
        Some(A),
        &[value_arg(ActorValue::Health), z_number(500.0)],
    );
    assert_eq!(fixture.eval(0x02e, A), 1.0);
    assert_eq!(fixture.eval(0x1af, A), 0.0);

    let mut second = super::fixture::fixture();

    second.call(0x08b, Some(A), &[]);
    assert_eq!(second.eval(0x02e, A), 1.0);
    second.eval(0x08c, A);
    assert_eq!(second.eval(0x02e, A), 0.0);

    let _ = RefIndex::STATIC;
}

#[test]
fn kills_all_actors_and_respects_invulnerability() {
    let mut fixture = fixture();

    fixture.eval(0x24c, A);
    fixture.call(0x08b, Some(PLAYER), &[]);
    assert_eq!(fixture.eval(0x02e, PLAYER), 0.0);
    fixture.eval(0x24c, A);
    fixture.call(0x08b, Some(PLAYER), &[]);
    assert_eq!(fixture.eval(0x02e, PLAYER), 1.0);

    let mut all = super::fixture::fixture();

    all.call(0x13f, None, &[]);

    for actor in [PLAYER, A, B, CREATURE_REF] {
        assert_eq!(all.eval(0x02e, actor), 1.0);
    }

    assert_eq!(all.call(0x054, None, &[ref_arg(RefIndex::CREATURE)]), 1.0);

    let _ = (CREATURE_BASE, NPC_A);
}

#[test]
fn invulnerable_player_survives_lethal_actor_value_damage() {
    let mut fixture = fixture();

    fixture.eval(0x24c, A);
    fixture.call(
        0x181,
        Some(PLAYER),
        &[value_arg(ActorValue::Health), z_number(9999.0)],
    );
    assert_eq!(fixture.eval(0x02e, PLAYER), 0.0);

    fixture.eval(0x24c, A);
    fixture.eval(0x08c, PLAYER);
    assert_eq!(fixture.eval(0x02e, PLAYER), 0.0);
}
