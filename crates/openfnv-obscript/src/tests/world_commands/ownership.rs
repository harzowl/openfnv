//! Reference, cell and actor ownership command tests.

use std::collections::BTreeMap;

use openfnv_data::{LockData, Teleport, Transform};
use openfnv_test_support::script::{integer_arg as integer, ref_arg};

use super::fixture::{A, ACTOR_REF, B, C, CELL_EXT, CELL_INT, FACTION, PLAYER, RefIndex, fixture};

#[test]
fn sets_and_queries_reference_ownership() {
    let mut fixture = fixture();

    assert_eq!(fixture.eval(0x116, A), 0.0);

    fixture.call(0x117, Some(A), &[ref_arg(RefIndex::ACTOR_BASE)]);
    assert_eq!(fixture.eval(0x116, A), 0.0);
    assert_eq!(
        fixture.call(0x116, Some(A), &[ref_arg(RefIndex::ACTOR_BASE)]),
        1.0
    );
    assert_eq!(
        fixture.call(0x116, Some(A), &[ref_arg(RefIndex::PLAYER_BASE)]),
        0.0
    );

    fixture.call(0x117, Some(B), &[]);
    assert_eq!(fixture.eval(0x116, B), 1.0);
    assert_eq!(
        fixture.call(0x116, Some(B), &[ref_arg(RefIndex::PLAYER_BASE)]),
        1.0
    );
    assert_eq!(
        fixture.call(0x116, Some(B), &[ref_arg(RefIndex::ACTOR_BASE)]),
        0.0
    );

    fixture.call(0x18c, Some(A), &[]);
    assert_eq!(
        fixture.call(0x116, Some(A), &[ref_arg(RefIndex::ACTOR_BASE)]),
        0.0
    );
}

#[test]
fn sets_and_queries_cell_ownership() {
    let mut fixture = fixture();

    assert_eq!(
        fixture.call(
            0x118,
            Some(ACTOR_REF),
            &[ref_arg(RefIndex::OWNED_CELL), ref_arg(RefIndex::FACTION)]
        ),
        1.0
    );
    assert_eq!(
        fixture.call(0x118, Some(ACTOR_REF), &[ref_arg(RefIndex::OWNED_CELL)]),
        0.0
    );

    fixture.call(
        0x119,
        None,
        &[ref_arg(RefIndex::CELL_INT), ref_arg(RefIndex::ACTOR_BASE)],
    );
    assert_eq!(
        fixture.call(
            0x118,
            Some(ACTOR_REF),
            &[ref_arg(RefIndex::CELL_INT), ref_arg(RefIndex::ACTOR_BASE)]
        ),
        1.0
    );

    fixture.call(0x119, None, &[ref_arg(RefIndex::CELL_INT)]);
    assert_eq!(
        fixture.call(0x118, Some(ACTOR_REF), &[ref_arg(RefIndex::CELL_INT)]),
        1.0
    );
    assert_eq!(
        fixture.call(
            0x118,
            Some(ACTOR_REF),
            &[ref_arg(RefIndex::CELL_INT), ref_arg(RefIndex::ACTOR_BASE)]
        ),
        0.0
    );
}

#[test]
fn checks_whether_an_actor_is_in_its_owned_cell() {
    let mut fixture = fixture();

    assert_eq!(fixture.eval(0x092, ACTOR_REF), 1.0);
    assert_eq!(fixture.eval(0x092, C), 0.0);

    fixture
        .shared
        .actor_state
        .actors
        .entry(ACTOR_REF)
        .or_default()
        .factions = Some(BTreeMap::from([(FACTION, 0)]));
    assert_eq!(fixture.eval(0x092, ACTOR_REF), 0.0);

    fixture.call(
        0x119,
        None,
        &[ref_arg(RefIndex::OWNED_CELL), ref_arg(RefIndex::ACTOR_BASE)],
    );
    assert_eq!(fixture.eval(0x092, ACTOR_REF), 1.0);

    fixture.call(0x119, None, &[ref_arg(RefIndex::OWNED_CELL)]);
    assert_eq!(fixture.eval(0x092, ACTOR_REF), 0.0);

    fixture.call(0x119, None, &[ref_arg(RefIndex::CELL_EXT)]);
    assert_eq!(fixture.eval(0x092, PLAYER), 1.0);
}

#[test]
fn owner_lock_and_unlock_toggle_connected_owned_cells_public() {
    let mut fixture = fixture();
    let form = fixture.world.form(A).expect("reference form");
    let handle = fixture
        .world
        .reference_by_form(form)
        .expect("reference handle");
    let mut data = fixture
        .world
        .reference(handle)
        .expect("reference")
        .data()
        .clone();
    data.teleport = Some(Teleport {
        door: C,
        transform: Transform::default(),
    });
    data.lock = Some(LockData {
        level: 25,
        key: None,
        locked: true,
        broken_stage: 0,
    });

    let base = fixture.world.form(data.base).expect("base");
    let cell = fixture.world.cell_by_id(CELL_EXT).expect("cell");

    fixture
        .world
        .place_reference(form, base, cell, data)
        .expect("replace reference");

    fixture.call(
        0x119,
        None,
        &[ref_arg(RefIndex::CELL_EXT), ref_arg(RefIndex::ACTOR_BASE)],
    );

    let ext = fixture.world.cell_by_id(CELL_EXT).expect("exterior");
    let interior = fixture.world.cell_by_id(CELL_INT).expect("interior");

    fixture.call(0x073, Some(A), &[integer(1)]);
    assert!(fixture.world.cell_is_public(ext));
    assert!(!fixture.world.cell_is_public(interior));

    fixture.call(0x072, Some(A), &[integer(50), integer(1)]);
    assert!(!fixture.world.cell_is_public(ext));
    assert!(!fixture.world.cell_is_public(interior));
}
