//! Reference, cell, form-type and state query command tests.

use openfnv_core::{FormId, Position};
use openfnv_test_support::script::{integer_arg as integer, ref_arg, string_arg, z_number};

use super::fixture::{A, B, C, D, PLAYER, RefIndex, WorldFixture, fixture};

fn axis(value: u8) -> Vec<u8> {
    vec![value]
}

fn assert_reference_query(
    fixture: &mut WorldFixture,
    code: u16,
    owner: FormId,
    argument: u16,
    expected: f64,
) {
    assert_eq!(
        fixture.call(code, Some(owner), &[ref_arg(argument)]),
        expected
    );
}

#[test]
fn queries_cell_and_worldspace_membership() {
    let mut fixture = fixture();

    assert_reference_query(&mut fixture, 0x020, A, RefIndex::B, 1.0);
    assert_reference_query(&mut fixture, 0x020, A, RefIndex::C, 0.0);
    assert_reference_query(&mut fixture, 0x020, PLAYER, RefIndex::A, 1.0);
    assert_reference_query(&mut fixture, 0x043, A, RefIndex::CELL_EXT, 1.0);
    assert_reference_query(&mut fixture, 0x043, A, RefIndex::CELL_INT, 0.0);
    assert_reference_query(&mut fixture, 0x043, C, RefIndex::CELL_INT, 1.0);
    assert_eq!(
        fixture.call(
            0x0e6,
            Some(A),
            &[ref_arg(RefIndex::CELL_INT), ref_arg(RefIndex::C)]
        ),
        1.0
    );
    assert_eq!(
        fixture.call(
            0x0e6,
            Some(A),
            &[ref_arg(RefIndex::CELL_EXT), ref_arg(RefIndex::ZERO)]
        ),
        1.0
    );
    assert_reference_query(&mut fixture, 0x136, A, RefIndex::WORLDSPACE, 1.0);
    assert_reference_query(&mut fixture, 0x136, C, RefIndex::WORLDSPACE, 0.0);
    assert_reference_query(&mut fixture, 0x136, A, RefIndex::STATIC_BASE, 0.0);
}

#[test]
fn queries_reference_identity_base_and_form_type() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x088, Some(A), &[ref_arg(RefIndex::A)]), 1.0);
    assert_eq!(fixture.call(0x088, Some(A), &[ref_arg(RefIndex::B)]), 0.0);
    assert_eq!(
        fixture.call(0x048, Some(A), &[ref_arg(RefIndex::STATIC_BASE)]),
        1.0
    );
    assert_eq!(
        fixture.call(0x048, Some(A), &[ref_arg(RefIndex::ITEM)]),
        0.0
    );
    assert_eq!(fixture.call(0x1aa, Some(A), &[string_arg("STAT")]), 1.0);
    assert_eq!(fixture.call(0x1aa, Some(A), &[string_arg("stat")]), 1.0);
    assert_eq!(fixture.call(0x1aa, Some(D), &[string_arg("WEAP")]), 1.0);
    assert_eq!(fixture.call(0x1aa, Some(D), &[string_arg("STAT")]), 0.0);
    assert_eq!(fixture.call(0x1b1, Some(A), &[integer(32)]), 1.0);
    assert_eq!(fixture.call(0x1b1, Some(D), &[integer(40)]), 1.0);
    assert_eq!(fixture.call(0x1b1, Some(D), &[integer(31)]), 0.0);
}

#[test]
fn queries_linked_parent_list_and_exists() {
    let mut fixture = fixture();

    assert_eq!(fixture.eval(0x16b, A).to_bits() as u32, B.raw());
    assert_eq!(fixture.eval(0x16b, D).to_bits() as u32, 0);
    assert_eq!(fixture.eval(0x113, B).to_bits() as u32, A.raw());
    assert_eq!(fixture.eval(0x113, A).to_bits() as u32, 0);
    assert_eq!(
        fixture.call(0x174, Some(A), &[ref_arg(RefIndex::LIST)]),
        1.0
    );
    assert_eq!(
        fixture.call(0x174, Some(D), &[ref_arg(RefIndex::LIST)]),
        0.0
    );
    assert_eq!(fixture.call(0x19f, Some(A), &[ref_arg(RefIndex::B)]), 1.0);
    assert_eq!(fixture.call(0x19f, Some(A), &[ref_arg(RefIndex::A)]), 0.0);
}

#[test]
fn queries_starting_pose_and_heading() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x00a, Some(A), &[axis(b'X')]), 0.0);
    assert!((fixture.call(0x063, Some(A), &[ref_arg(RefIndex::B)]) - 90.0).abs() < 1e-3);
    fixture.view.feet = Position::ZERO;

    let start_y = fixture.call(0x00b, Some(C), &[axis(b'Y')]);
    assert!((start_y - 0.5_f64.to_degrees()).abs() < 1e-3);

    fixture.call(0x007, Some(A), &[axis(b'Z'), z_number(25.0)]);
    fixture.call(0x009, Some(C), &[axis(b'Y'), z_number(0.0)]);
    assert_eq!(fixture.call(0x006, Some(A), &[axis(b'Z')]), 25.0);
    assert_eq!(fixture.call(0x00a, Some(A), &[axis(b'Z')]), 0.0);
    assert_eq!(fixture.call(0x008, Some(C), &[axis(b'Y')]), 0.0);
    assert!((fixture.call(0x00b, Some(C), &[axis(b'Y')]) - start_y).abs() < 1e-3);
}

fn assert_destruction_and_lock_queries(fixture: &mut WorldFixture) {
    assert_eq!(fixture.eval(0x0cb, C), 0.0);
    fixture.call(0x0cc, Some(C), &[integer(1)]);
    assert_eq!(fixture.eval(0x0cb, C), 1.0);
    fixture.eval(0x1d8, C);
    assert_eq!(fixture.eval(0x0cb, C), 0.0);

    assert_eq!(fixture.eval(0x0d7, C), 1.0);
    assert_eq!(fixture.eval(0x09d, C), 2.0);
    fixture.call(0x0dd, Some(C), &[integer(0)]);
    assert_eq!(fixture.eval(0x09d, C), 0.0);
    assert_eq!(fixture.eval(0x0d7, C), 1.0);
    fixture.call(0x0d8, Some(C), &[integer(0)]);
    assert_eq!(fixture.eval(0x0d7, C), 0.0);
    fixture.call(0x0d8, Some(C), &[integer(1)]);
    assert_eq!(fixture.eval(0x09d, C), 2.0);
}

fn assert_open_state_queries(fixture: &mut WorldFixture) {
    assert_eq!(fixture.eval(0x005, C), 1.0);
    assert_eq!(fixture.eval(0x041, C), 50.0);
    assert_eq!(fixture.eval(0x20a, C), 0.0);
    fixture.eval(0x073, C);
    assert_eq!(fixture.eval(0x005, C), 0.0);
    assert_eq!(fixture.eval(0x041, C), 50.0);
    fixture.call(0x072, Some(C), &[integer(75)]);
    assert_eq!(fixture.eval(0x005, C), 1.0);
    assert_eq!(fixture.eval(0x041, C), 75.0);
    fixture.eval(0x072, C);
    assert_eq!(fixture.eval(0x041, C), 75.0);

    assert_eq!(fixture.eval(0x005, B), 2.0);
    assert_eq!(fixture.eval(0x20a, B), 1.0);
    assert_eq!(fixture.eval(0x041, B), 25.0);
    fixture.eval(0x073, B);
    assert_eq!(fixture.eval(0x005, B), 0.0);
    assert_eq!(fixture.eval(0x20a, B), 0.0);
}

#[test]
fn queries_destruction_locks_open_state_region_and_persistence() {
    let mut fixture = fixture();

    assert_destruction_and_lock_queries(&mut fixture);
    assert_open_state_queries(&mut fixture);

    fixture.view.feet = Position::from_xy(10.0, 20.0);
    assert_eq!(fixture.call(0x260, None, &[ref_arg(RefIndex::REGION)]), 1.0);
    assert_eq!(fixture.call(0x264, None, &[ref_arg(RefIndex::REGION)]), 1.0);
    fixture.view.feet = Position::from_xy(200.0, 200.0);
    assert_eq!(fixture.call(0x260, None, &[ref_arg(RefIndex::REGION)]), 0.0);
    assert_eq!(fixture.call(0x264, None, &[ref_arg(RefIndex::REGION)]), 0.0);

    assert_eq!(fixture.call(0x276, None, &[]), 1.0);
    assert_eq!(fixture.call(0x135, None, &[]), 0.0);

    fixture.call(0x230, None, &[ref_arg(RefIndex::D)]);
    assert_eq!(fixture.shared.reference_state.last_exterior_door, Some(D));
}
