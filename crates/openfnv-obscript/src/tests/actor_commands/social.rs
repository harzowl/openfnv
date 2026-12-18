//! Disposition, perk and actor flag command tests.

use super::fixture::{A, PLAYER, RefIndex, fixture};
use openfnv_test_support::script::{integer_arg as integer, ref_arg};

#[test]
fn reads_and_edits_disposition_with_friend_threshold() {
    let mut fixture = fixture();
    let other = || ref_arg(RefIndex::B);

    fixture.assert_call(0x04c, Some(A), &[other()], 10.0);
    fixture.assert_call(0x184, Some(A), &[other(), integer(25)], 25.0);
    fixture.assert_call(0x04c, Some(A), &[other()], 25.0);
    fixture.assert_call(0x053, Some(A), &[other(), integer(-5)], 20.0);
    fixture.assert_eval(0x193, A, 0.0);
    fixture.eval(0x195, A);
    fixture.assert_eval(0x193, A, 1.0);
    fixture.assert_call(0x04c, Some(A), &[ref_arg(RefIndex::PLAYER)], 50.0);
}

#[test]
fn adds_removes_and_queries_perks() {
    let mut fixture = fixture();
    let perk_a = || ref_arg(RefIndex::PERKONE);

    fixture.assert_call(0x1c1, Some(A), &[perk_a()], 0.0);
    fixture.assert_call(0x176, Some(A), &[perk_a()], 1.0);
    fixture.assert_call(0x176, Some(A), &[perk_a()], 2.0);
    fixture.assert_call(0x176, Some(A), &[perk_a()], 2.0);
    fixture.assert_call(0x1c1, Some(A), &[perk_a()], 1.0);
    fixture.assert_call(0x1a8, Some(A), &[perk_a()], 0.0);
    fixture.assert_call(0x1c1, Some(A), &[perk_a()], 0.0);
    fixture.assert_call(0x176, Some(A), &[ref_arg(RefIndex::PERKTWO)], 1.0);
}

#[test]
fn stores_unconscious_teammate_and_friendly_hit_state() {
    let mut fixture = fixture();

    fixture.assert_eval(0x0f2, A, 0.0);
    fixture.assert_call(0x0f1, Some(A), &[integer(1)], 0.0);
    fixture.assert_eval(0x0f2, A, 1.0);
    fixture.assert_call(0x0f1, Some(A), &[integer(0)], 0.0);
    fixture.assert_eval(0x0f2, A, 0.0);

    fixture.assert_eval(0x152, A, 0.0);
    fixture.assert_call(0x151, Some(A), &[integer(1)], 0.0);
    fixture.assert_eval(0x152, A, 1.0);
    fixture.assert_eval(0x120, A, 0.0);

    fixture.assert_eval(0x1c6, A, 0.0);
    fixture.assert_call(0x1c5, Some(A), &[integer(1)], 0.0);
    fixture.assert_eval(0x1c6, A, 1.0);
    fixture.assert_call(0x1c7, None, &[], 1.0);
    fixture.assert_call(0x04c, Some(PLAYER), &[ref_arg(RefIndex::A)], 0.0);
}
