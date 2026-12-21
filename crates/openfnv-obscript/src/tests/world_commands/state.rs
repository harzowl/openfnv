//! Form-list, leveled-list, cell and water editing command tests.

use openfnv_test_support::script::{integer_arg as integer, ref_arg, z_number};

use super::fixture::{
    A, CELL_INT, D, ITEM, LEVELED, LIST, RefIndex, STATIC_BASE, WATER_SOURCE, WATER_TARGET,
    WorldFixture, fixture,
};

#[test]
fn edits_cell_public_flag_and_form_lists() {
    let mut fixture = fixture();

    assert_public(&fixture, false);
    fixture.call(0x0bb, None, &[ref_arg(RefIndex::CELL_INT), integer(1)]);
    assert_public(&fixture, true);
    fixture.call(0x0bb, None, &[ref_arg(RefIndex::CELL_INT), integer(0)]);
    assert_public(&fixture, false);

    assert_eq!(
        fixture.call(0x174, Some(A), &[ref_arg(RefIndex::LIST)]),
        1.0
    );
    fixture.call(
        0x233,
        None,
        &[ref_arg(RefIndex::LIST), ref_arg(RefIndex::ITEM)],
    );

    let forms = &fixture
        .world
        .form_list_by_form(LIST)
        .expect("form list")
        .forms;
    assert!(forms.contains(&ITEM));
    assert!(forms.contains(&STATIC_BASE));
    assert_eq!(
        fixture.call(0x174, Some(D), &[ref_arg(RefIndex::LIST)]),
        1.0
    );
}

fn assert_public(fixture: &super::fixture::WorldFixture, expected: bool) {
    let cell = fixture.world.cell_by_id(CELL_INT).expect("cell");

    assert_eq!(
        fixture.world.cell(cell).expect("cell").data().is_public(),
        expected
    );
}

fn assert_leveled_entry_added(fixture: &mut WorldFixture) {
    assert!(
        fixture
            .world
            .leveled_item_by_form(LEVELED)
            .expect("leveled")
            .entries
            .is_empty()
    );
    fixture.call(
        0x236,
        None,
        &[
            ref_arg(RefIndex::LEVELED),
            ref_arg(RefIndex::ITEM),
            integer(3),
            integer(2),
            z_number(50.0),
        ],
    );

    let entry = fixture
        .world
        .leveled_item_by_form(LEVELED)
        .expect("leveled")
        .entries
        .first()
        .cloned()
        .expect("entry");
    assert_eq!(entry.level, 3);
    assert_eq!(entry.item, ITEM);
    assert_eq!(entry.count, 2);
    assert!((entry.condition.unwrap_or(0.0) - 0.5).abs() < 1e-6);
}

fn assert_water_remaps(fixture: &mut WorldFixture) {
    fixture.call(
        0x237,
        None,
        &[
            ref_arg(RefIndex::WATER_SOURCE),
            ref_arg(RefIndex::WATER_TARGET),
        ],
    );
    assert_eq!(fixture.world.water_remap(WATER_SOURCE), Some(WATER_TARGET));
    fixture.call(
        0x237,
        None,
        &[
            ref_arg(RefIndex::STATIC_BASE),
            ref_arg(RefIndex::WATER_TARGET),
        ],
    );
    assert_eq!(fixture.world.water_remap(STATIC_BASE), None);
}

#[test]
fn adds_leveled_item_entries_and_remaps_water_types() {
    let mut fixture = fixture();

    assert_leveled_entry_added(&mut fixture);
    assert_water_remaps(&mut fixture);
}
