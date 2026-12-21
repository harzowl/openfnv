//! Inventory, equipment and container command tests.

use openfnv_core::{FormId, Seconds};
use openfnv_data::ScriptReference;
use openfnv_test_support::script::{arguments, integer_arg as integer, line, ref_arg, z_number};

use super::inventory_fixture::{CRATE, CRATE_TWO, DOOR, ITEM, LIGHT, PLAYER, WEAPON, fixture};
use super::scheduler::{add_quest_script_with, view};
use super::script_with_body;
use crate::ScriptRuntime;

#[test]
fn adds_counts_removes_form_lists_and_health_percent() {
    let mut fixture = fixture();

    fixture.call(0x002, Some(PLAYER), &[ref_arg(2), integer(2)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(2)]), 2.0);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(6), integer(1)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(6)]), 2.0);
    assert_eq!(fixture.count(PLAYER, LIGHT), 1);
    assert_eq!(fixture.count(PLAYER, WEAPON), 1);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(7), integer(25)]);
    assert_eq!(fixture.call(0x030, Some(PLAYER), &[]), 25.0);
    fixture.call(0x052, Some(PLAYER), &[ref_arg(7), integer(100)]);
    assert_eq!(fixture.call(0x030, Some(PLAYER), &[]), 0.0);

    let _ = fixture.call(0x052, Some(PLAYER), &[ref_arg(6), integer(1)]);
    assert_eq!(fixture.count(PLAYER, LIGHT), 0);
    assert_eq!(fixture.count(PLAYER, WEAPON), 0);

    fixture.call(
        0x1bc,
        Some(PLAYER),
        &[ref_arg(4), integer(1), z_number(0.5)],
    );

    let gun = fixture
        .stacks(PLAYER)
        .into_iter()
        .find(|stack| stack.item == WEAPON)
        .expect("weapon stack");
    assert!((gun.condition - 0.5).abs() < 1e-6);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(2), integer(1)]);
    assert_eq!(fixture.call(0x27a, Some(PLAYER), &[]), 2.0);
}

#[test]
fn seeds_containers_and_transfers_or_resets_items() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x02f, Some(CRATE), &[ref_arg(2)]), 3.0);
    assert_eq!(fixture.call(0x27a, Some(CRATE), &[]), 3.0);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(2), integer(4)]);

    let _ = fixture.call(0x0ad, Some(PLAYER), &[ref_arg(5)]);
    assert_eq!(fixture.count(PLAYER, ITEM), 0);
    assert_eq!(fixture.count(CRATE, ITEM), 7);

    let _ = fixture.call(0x14b, Some(CRATE), &[ref_arg(8)]);
    assert_eq!(fixture.count(CRATE_TWO, ITEM), 10);
    assert_eq!(fixture.count(CRATE, LIGHT), 1);

    let _ = fixture.call(0x1ed, Some(CRATE), &[]);
    assert_eq!(fixture.count(CRATE, ITEM), 3);
    assert_eq!(fixture.count(CRATE, WEAPON), 2);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(2), integer(2)]);
    fixture.call(0x002, Some(PLAYER), &[ref_arg(3), integer(1)]);
    fixture.call(0x002, Some(PLAYER), &[ref_arg(4), integer(1)]);

    let _ = fixture.call(
        0x249,
        Some(PLAYER),
        &[ref_arg(5), integer(0), integer(1), integer(24)],
    );
    assert_eq!(fixture.count(PLAYER, LIGHT), 0);
    assert_eq!(fixture.count(PLAYER, ITEM), 2);
    assert_eq!(fixture.count(PLAYER, WEAPON), 1);

    let _ = fixture.call(
        0x249,
        Some(PLAYER),
        &[
            ref_arg(12),
            integer(0),
            integer(1),
            integer(-1),
            ref_arg(10),
        ],
    );
    assert_eq!(fixture.count(PLAYER, ITEM), 2);
    assert_eq!(fixture.count(PLAYER, WEAPON), 0);
}

#[test]
fn equips_items_and_computes_armor_and_clothing_values() {
    let mut fixture = fixture();

    fixture.call(0x002, Some(PLAYER), &[ref_arg(3), integer(1)]);
    fixture.call(0x0ee, Some(PLAYER), &[ref_arg(3)]);
    assert_eq!(fixture.call(0x0b6, Some(PLAYER), &[ref_arg(3)]), 1.0);
    assert!((fixture.call(0x051, Some(PLAYER), &[]) - 10.0).abs() < 1e-6);
    assert_eq!(fixture.call(0x112, Some(PLAYER), &[]), 1.0);
    assert!((fixture.call(0x029, Some(PLAYER), &[]) - 7.0).abs() < 1e-6);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(11), integer(1)]);
    fixture.call(0x0ee, Some(PLAYER), &[ref_arg(11)]);
    assert_eq!(fixture.call(0x112, Some(PLAYER), &[]), 2.0);
    assert_eq!(fixture.call(0x0b6, Some(PLAYER), &[ref_arg(3)]), 0.0);
    assert!((fixture.call(0x051, Some(PLAYER), &[]) - 20.0).abs() < 1e-6);
    assert!((fixture.call(0x029, Some(PLAYER), &[]) - 12.0).abs() < 1e-6);

    fixture.call(0x0ef, Some(PLAYER), &[ref_arg(11)]);
    assert_eq!(fixture.call(0x0b6, Some(PLAYER), &[ref_arg(11)]), 0.0);
    assert_eq!(fixture.call(0x051, Some(PLAYER), &[]), 0.0);

    fixture.call(0x0ee, Some(PLAYER), &[ref_arg(4)]);
    assert_eq!(fixture.call(0x0b6, Some(PLAYER), &[ref_arg(4)]), 0.0);
}

#[test]
fn stores_item_values_barter_gold_and_stolen_totals() {
    let mut fixture = fixture();

    fixture.call(0x155, Some(LIGHT), &[integer(999)]);
    assert_eq!(
        fixture.shared.inventory_state.item_values.get(&LIGHT),
        Some(&999)
    );

    assert_eq!(fixture.call(0x108, Some(PLAYER), &[]), 0.0);
    fixture.call(0x107, Some(PLAYER), &[integer(100)]);
    assert_eq!(fixture.call(0x108, Some(PLAYER), &[]), 100.0);
    fixture.call(0x106, Some(PLAYER), &[integer(-30)]);
    assert_eq!(fixture.call(0x108, Some(PLAYER), &[]), 70.0);

    assert_eq!(fixture.call(0x0be, None, &[]), 0.0);
    fixture.call(0x0bf, None, &[integer(50)]);
    assert_eq!(fixture.call(0x0be, None, &[]), 50.0);
    fixture.call(0x0bf, None, &[integer(-20)]);
    assert_eq!(fixture.call(0x0be, None, &[]), 30.0);
}

fn reference_extra(
    fixture: &super::inventory_fixture::Fixture,
    form: FormId,
) -> Option<&crate::ReferenceExtraOverrides> {
    fixture
        .shared
        .reference_state
        .references
        .get(&form)
        .map(|state| &state.extra)
}

#[test]
fn stores_power_armor_merchant_minimal_use_and_horse_flags() {
    let mut fixture = fixture();

    fixture.call(0x229, None, &[integer(1)]);
    assert!(fixture.shared.inventory_state.pc_can_use_power_armor);
    fixture.call(0x229, None, &[integer(0)]);
    assert!(!fixture.shared.inventory_state.pc_can_use_power_armor);

    fixture.call(0x1b7, Some(PLAYER), &[ref_arg(8)]);
    assert_eq!(
        reference_extra(&fixture, PLAYER).and_then(|extra| extra.merchant_container),
        Some(CRATE_TWO)
    );
    fixture.call(0x1b8, Some(PLAYER), &[]);
    assert_eq!(
        reference_extra(&fixture, PLAYER).and_then(|extra| extra.merchant_container),
        None
    );

    fixture.call(0x228, Some(DOOR), &[integer(1)]);
    assert_eq!(
        reference_extra(&fixture, DOOR).and_then(|extra| extra.minimal_use),
        Some(true)
    );
    fixture.call(0x228, Some(CRATE), &[integer(1)]);
    assert_eq!(
        reference_extra(&fixture, CRATE).and_then(|extra| extra.minimal_use),
        None
    );
    assert_eq!(fixture.call(0x11a, Some(PLAYER), &[]), 0.0);
}

#[test]
fn reads_script_container_reference() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x0cf, Some(PLAYER), &[]), 0.0);
    fixture.view.container = Some(CRATE);

    let result = fixture.call(0x0cf, Some(PLAYER), &[]);
    assert_eq!(result.to_bits() as u32, CRATE.raw());
}

#[test]
fn transfers_preserve_or_clear_item_ownership() {
    let owner = FormId::from_raw(0x0100_0999);
    let mut kept = fixture();
    let _ = kept.call(0x0ad, Some(CRATE), &[ref_arg(1), integer(1)]);
    let stack = kept
        .stacks(PLAYER)
        .into_iter()
        .find(|stack| stack.item == ITEM)
        .expect("item transferred");
    assert_eq!(stack.owner, Some(owner));

    let mut cleared = fixture();
    let _ = cleared.call(0x0ad, Some(CRATE), &[ref_arg(1)]);
    let stack = cleared
        .stacks(PLAYER)
        .into_iter()
        .find(|stack| stack.item == ITEM)
        .expect("item transferred");
    assert_eq!(stack.owner, None);
}

#[test]
fn runtime_runs_compiled_inventory_script() {
    let mut fixture = fixture();
    let data = arguments(&[ref_arg(2), integer(2)]);
    let script = script_with_body(
        line(Some(1), 0x1002, &data),
        vec![
            ScriptReference::Form { form: PLAYER },
            ScriptReference::Form { form: ITEM },
        ],
    );
    add_quest_script_with(&mut fixture.world, 0x0100_0100, script, 0.1);

    let mut runtime = ScriptRuntime::new(&fixture.world);
    runtime.update(&mut fixture.world, Seconds::new(0.1), &view());

    let inventory = runtime.inventory(&fixture.world, PLAYER);

    assert_eq!(
        inventory
            .iter()
            .filter(|stack| stack.item == ITEM)
            .map(|stack| stack.count)
            .sum::<i32>(),
        2
    );
}
