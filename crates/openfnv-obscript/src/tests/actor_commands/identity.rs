//! Actor identity and classification command tests.

use super::fixture::{A, B, CREATURE_REF, PLAYER, RefIndex, STATIC_REF, fixture};
use openfnv_test_support::script::{integer_arg as integer, ref_arg};

#[test]
fn identifies_actor_creature_and_race_properties() {
    let mut fixture = fixture();

    fixture.assert_eval(0x161, A, 1.0);
    fixture.assert_eval(0x161, PLAYER, 1.0);
    fixture.assert_eval(0x161, STATIC_REF, 0.0);
    fixture.assert_eval(0x040, CREATURE_REF, 1.0);
    fixture.assert_eval(0x040, A, 0.0);
    fixture.assert_call(0x1b6, Some(CREATURE_REF), &[integer(6)], 1.0);
    fixture.assert_call(0x1b6, Some(CREATURE_REF), &[integer(0)], 0.0);
    fixture.assert_eval(0x16d, B, 1.0);
    fixture.assert_eval(0x16d, A, 0.0);
    fixture.assert_eval(0x0fe, A, 1.0);
    fixture.assert_eval(0x0fe, B, 0.0);
    fixture.assert_call(0x045, Some(A), &[ref_arg(RefIndex::RACE)], 1.0);
    fixture.assert_call(0x045, Some(B), &[ref_arg(RefIndex::RACE)], 0.0);
    fixture.assert_call(0x044, Some(A), &[ref_arg(RefIndex::CLASS)], 1.0);
    fixture.assert_call(0x044, Some(B), &[ref_arg(RefIndex::CLASS)], 0.0);
    fixture.assert_call(0x046, Some(A), &[integer(0)], 1.0);
    fixture.assert_call(0x046, Some(B), &[integer(1)], 1.0);
    fixture.assert_call(0x1ab, Some(A), &[ref_arg(RefIndex::VOICE)], 1.0);
    fixture.assert_call(0x1ab, Some(A), &[ref_arg(RefIndex::CLASS)], 0.0);
}

#[test]
fn compares_actors_against_each_other_and_the_player() {
    let mut fixture = fixture();
    let actor_a = || ref_arg(RefIndex::A);
    let actor_b = || ref_arg(RefIndex::B);

    fixture.assert_call(0x02b, Some(A), &[actor_a()], 1.0);
    fixture.assert_call(0x02b, Some(A), &[actor_b()], 0.0);
    fixture.assert_call(0x02c, Some(A), &[actor_b()], 0.0);
    fixture.assert_call(0x02c, Some(A), &[actor_a()], 1.0);
    fixture.assert_eval(0x086, A, 1.0);
    fixture.assert_eval(0x086, B, 0.0);
    fixture.assert_eval(0x087, A, 1.0);
    fixture.assert_eval(0x087, B, 0.0);
    fixture.assert_call(0x082, None, &[ref_arg(RefIndex::RACE)], 1.0);
    fixture.assert_call(0x081, None, &[ref_arg(RefIndex::CLASS)], 1.0);
    fixture.assert_call(0x083, None, &[integer(0)], 1.0);
}

#[test]
fn reports_alignment_sneaking_and_evil_factions() {
    let mut fixture = fixture();

    fixture.assert_call(0x1da, Some(A), &[integer(1)], 1.0);
    fixture.assert_call(0x1da, Some(A), &[integer(3)], 0.0);
    fixture.assert_eval(0x11e, A, 0.0);
    fixture.assert_eval(0x139, A, 1.0);
    fixture.assert_eval(0x139, B, 0.0);
}
