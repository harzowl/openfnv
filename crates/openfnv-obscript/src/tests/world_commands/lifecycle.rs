//! Reference transform, spawning, dropping and deletion command tests.

use openfnv_core::FormId;
use openfnv_test_support::script::{integer_arg as integer, ref_arg, z_number};

use super::fixture::{A, CELL_EXT, ITEM, PLAYER, RefIndex, fixture};

fn axis(value: u8) -> Vec<u8> {
    vec![value]
}

fn returned_form(value: f64) -> FormId {
    FormId::from_raw(value.to_bits() as u32)
}

/// Returns the current command scale override for reference A.
fn scale_override(fixture: &super::fixture::WorldFixture) -> Option<f32> {
    fixture
        .shared
        .reference_state
        .references
        .get(&A)
        .and_then(|state| state.scale)
}

#[test]
fn rotates_scales_and_resets_reference_transforms() {
    let mut fixture = fixture();

    fixture.call(0x004, Some(A), &[axis(b'Z'), integer(90)]);

    let yaw = fixture
        .shared
        .reference_state
        .references
        .get(&A)
        .and_then(|state| state.transform)
        .expect("rotation override")
        .rotation
        .yaw;
    assert!((yaw.to_degrees() - 9.0).abs() < 1e-3, "{yaw}");

    fixture.call(0x13d, Some(A), &[z_number(0.5)]);
    assert_eq!(scale_override(&fixture), Some(1.5));
    fixture.call(0x13d, Some(A), &[z_number(1.0)]);
    assert_eq!(scale_override(&fixture), Some(2.0));
    fixture.call(0x13d, Some(A), &[z_number(-5.0)]);
    assert_eq!(scale_override(&fixture), Some(0.5));

    fixture.call(0x007, Some(A), &[axis(b'Z'), z_number(15.0)]);
    fixture.eval(0x011, A);

    let reset = fixture
        .shared
        .reference_state
        .references
        .get(&A)
        .and_then(|state| state.transform)
        .expect("reset transform");
    assert_eq!(reset.position.z, 0.0);
    assert!(reset.rotation.yaw.abs() < 1e-6);
}

fn spawn_one(fixture: &mut super::fixture::WorldFixture, parts: &[Vec<u8>]) -> FormId {
    returned_form(fixture.call(0x025, Some(A), parts))
}

#[test]
fn places_references_at_offsets() {
    let mut fixture = fixture();
    let before = fixture.world.references().count();
    let last = spawn_one(
        &mut fixture,
        &[ref_arg(RefIndex::ITEM), integer(2), integer(0), integer(0)],
    );
    assert_ne!(last.raw(), 0);
    assert_eq!(fixture.world.references().count(), before + 2);
    assert_eq!(fixture.world.reference_base(last), Some(ITEM));
    assert_eq!(fixture.world.reference_cell_id(last), Some(CELL_EXT));

    let placed = spawn_one(
        &mut fixture,
        &[ref_arg(RefIndex::ITEM), integer(1), integer(50), integer(0)],
    );
    assert_close_position(&fixture, placed, 0.0, 50.0);

    let behind = spawn_one(
        &mut fixture,
        &[ref_arg(RefIndex::ITEM), integer(1), integer(50), integer(1)],
    );
    assert_close_position(&fixture, behind, 0.0, -50.0);

    let left = spawn_one(
        &mut fixture,
        &[ref_arg(RefIndex::ITEM), integer(1), integer(50), integer(2)],
    );
    assert_close_position(&fixture, left, -50.0, 0.0);
}

fn assert_close_position(fixture: &super::fixture::WorldFixture, form: FormId, x: f32, y: f32) {
    let position = fixture
        .world
        .starting_transform(form)
        .expect("spawn transform")
        .position;
    assert!((position.x - x).abs() < 1e-5, "{} != {x}", position.x);
    assert!((position.y - y).abs() < 1e-5, "{} != {y}", position.y);
}

#[test]
fn places_references_at_health_percent() {
    let mut fixture = fixture();
    let healthy = returned_form(fixture.call(
        0x1bd,
        Some(A),
        &[ref_arg(RefIndex::ITEM), z_number(50.0), integer(1)],
    ));
    assert_eq!(
        fixture
            .shared
            .reference_state
            .references
            .get(&healthy)
            .and_then(|state| state.health),
        Some(50.0)
    );
}

#[test]
fn drops_items_and_marks_references_for_deletion() {
    let mut fixture = fixture();

    fixture.call(0x002, Some(PLAYER), &[ref_arg(RefIndex::ITEM), integer(3)]);
    assert_eq!(
        fixture.call(0x02f, Some(PLAYER), &[ref_arg(RefIndex::ITEM)]),
        3.0
    );

    let before = fixture.world.references().count();

    fixture.call(0x057, Some(PLAYER), &[ref_arg(RefIndex::ITEM), integer(2)]);
    assert_eq!(
        fixture.call(0x02f, Some(PLAYER), &[ref_arg(RefIndex::ITEM)]),
        1.0
    );
    assert_eq!(fixture.world.references().count(), before + 2);

    assert!(fixture.world.has_reference(A));
    fixture.eval(0x1bb, A);
    assert!(!fixture.world.has_reference(A));
    fixture.eval(0x1bb, PLAYER);
}
