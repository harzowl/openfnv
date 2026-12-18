//! Faction membership, reaction and flag command tests.

use super::fixture::{A, B, PLAYER, RefIndex, fixture};
use openfnv_test_support::script::{integer_arg as integer, ref_arg};

#[test]
fn reads_faction_membership_and_ranks() {
    let mut fixture = fixture();
    let fact_a = || ref_arg(RefIndex::FACTIONONE);
    let fact_b = || ref_arg(RefIndex::FACTIONTWO);

    fixture.assert_call(0x047, Some(A), &[fact_a()], 1.0);
    fixture.assert_call(0x047, Some(A), &[fact_b()], 0.0);
    fixture.assert_call(0x049, Some(A), &[fact_a()], 1.0);
    fixture.assert_call(0x049, Some(B), &[fact_b()], 0.0);
    fixture.assert_call(0x049, Some(A), &[fact_b()], -1.0);
    fixture.assert_call(0x03c, Some(A), &[fact_a(), ref_arg(RefIndex::B)], 2.0);
}

#[test]
fn edits_faction_membership_and_ranks() {
    let mut fixture = fixture();
    let first_faction = || ref_arg(RefIndex::FACTIONONE);
    let second_faction = || ref_arg(RefIndex::FACTIONTWO);

    fixture.assert_call(0x089, Some(A), &[first_faction(), integer(3)], 0.0);
    fixture.assert_call(0x049, Some(A), &[first_faction()], 3.0);
    fixture.assert_call(0x08a, Some(A), &[first_faction(), integer(-1)], 0.0);
    fixture.assert_call(0x049, Some(A), &[first_faction()], 2.0);
    fixture.assert_call(0x17f, Some(A), &[second_faction(), integer(0)], 0.0);
    fixture.assert_call(0x047, Some(A), &[second_faction()], 1.0);
    fixture.assert_call(0x02a, Some(A), &[ref_arg(RefIndex::B)], 1.0);
    fixture.assert_call(0x180, Some(A), &[second_faction()], 0.0);
    fixture.assert_call(0x02a, Some(A), &[ref_arg(RefIndex::B)], 0.0);
    fixture.eval(0x214, A);
    fixture.assert_call(0x047, Some(A), &[first_faction()], 0.0);
}

#[test]
fn edits_pc_faction_flags_and_crime_counts() {
    let mut fixture = fixture();
    let fact_a = || ref_arg(RefIndex::FACTIONONE);

    fixture.assert_call(0x084, None, &[fact_a()], 0.0);
    fixture.assert_call(0x17f, Some(PLAYER), &[fact_a(), integer(0)], 0.0);
    fixture.assert_call(0x084, None, &[fact_a()], 1.0);
    fixture.assert_eval(0x085, A, 1.0);
    fixture.assert_eval(0x085, B, 0.0);
    fixture.assert_eval(0x0c0, A, 0.0);
    fixture.assert_call(0x0ab, Some(A), &[integer(1)], 0.0);
    fixture.assert_eval(0x0c0, A, 1.0);
    fixture.assert_eval(0x074, A, 0.0);
    fixture.assert_eval(0x075, A, 0.0);
}

#[test]
fn reads_and_edits_faction_reactions() {
    let mut fixture = fixture();
    let pair = [ref_arg(RefIndex::FACTIONONE), ref_arg(RefIndex::FACTIONTWO)];

    fixture.assert_call(0x0a7, None, &pair, 3.0);
    fixture.assert_call(
        0x0a8,
        None,
        &[pair[0].clone(), pair[1].clone(), integer(7)],
        0.0,
    );
    fixture.assert_call(
        0x0a9,
        None,
        &[pair[0].clone(), pair[1].clone(), integer(-2)],
        0.0,
    );
    fixture.assert_call(0x0a7, None, &pair, 5.0);
    fixture.assert_call(0x1c2, Some(A), &[ref_arg(RefIndex::B)], 1.0);
}

#[test]
fn edits_and_pairs_faction_combat_reactions() {
    let mut fixture = fixture();
    let pair = [ref_arg(RefIndex::FACTIONONE), ref_arg(RefIndex::FACTIONTWO)];

    fixture.assert_call(0x078, None, &pair, 0.0);
    fixture.assert_call(0x1c2, Some(A), &[ref_arg(RefIndex::B)], 1.0);
    fixture.assert_call(
        0x079,
        None,
        &[pair[0].clone(), pair[1].clone(), integer(1)],
        0.0,
    );
    fixture.assert_call(0x1c2, Some(A), &[ref_arg(RefIndex::B)], 3.0);

    for (get, set) in [
        (0x0c1, 0x0c2),
        (0x0c3, 0x0c4),
        (0x0c5, 0x0c6),
        (0x0c7, 0x0c8),
    ] {
        let faction = ref_arg(RefIndex::FACTIONONE);
        fixture.assert_call(get, None, std::slice::from_ref(&faction), 0.0);
        fixture.assert_call(set, None, &[faction.clone(), integer(1)], 0.0);
        fixture.assert_call(get, None, &[faction], 1.0);
    }
}
