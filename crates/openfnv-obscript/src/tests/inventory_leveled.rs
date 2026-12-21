//! Leveled item list and actor base inventory command tests.

use openfnv_core::FormId;
use openfnv_data::{LeveledItem, LeveledItemEntry, RecordKind, ScriptReference};
use openfnv_test_support::script::{integer_arg as integer, ref_arg, z_number};

use super::inventory_fixture::{
    ACTOR_REF, Fixture, ITEM, LEVELED_CRATE, LEVELED_GLOBAL, LEVELED_SINGLE, LIGHT, PLAYER, WEAPON,
    fixture,
};
use crate::random::RandomGenerator;

#[test]
fn resolves_leveled_item_lists_for_add_remove_and_counts() {
    let mut fixture = fixture();

    fixture.call(0x002, Some(PLAYER), &[ref_arg(13), integer(3)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(13)]), 6.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(3)]), 6.0);

    let stack = fixture
        .stacks(PLAYER)
        .into_iter()
        .find(|stack| stack.item == LIGHT)
        .expect("resolved light stack");
    assert_eq!(stack.count, 6);
    assert_eq!(stack.leveled_item, Some(LEVELED_SINGLE));

    let _ = fixture.call(0x052, Some(PLAYER), &[ref_arg(13), integer(2)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(13)]), 4.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(3)]), 4.0);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(14), integer(2)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(14)]), 6.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(2)]), 2.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(4)]), 4.0);

    fixture.call(0x002, Some(PLAYER), &[ref_arg(17), integer(1)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(17)]), 4.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(3)]), 8.0);

    fixture.call(
        0x1bc,
        Some(PLAYER),
        &[ref_arg(13), integer(1), z_number(0.5)],
    );
    assert!(
        fixture
            .stacks(PLAYER)
            .into_iter()
            .any(|stack| stack.leveled_item == Some(LEVELED_SINGLE)
                && (stack.condition - 0.5).abs() < 1e-6),
        "conditioned leveled stack missing"
    );
}

fn add_level_list(fixture: &mut Fixture, level: u32) {
    fixture.view.player_level = level;
    fixture.call(0x002, Some(PLAYER), &[ref_arg(15), integer(1)]);
}

#[test]
fn selects_leveled_entries_by_holder_level() {
    let mut fixture = fixture();

    for (level, item_count, light_count, total) in [(1, 1.0, 0.0, 1.0), (3, 1.0, 2.0, 3.0)] {
        add_level_list(&mut fixture, level);

        let item = fixture.call(0x02f, Some(PLAYER), &[ref_arg(2)]);
        let light = fixture.call(0x02f, Some(PLAYER), &[ref_arg(3)]);
        let leveled = fixture.call(0x02f, Some(PLAYER), &[ref_arg(15)]);
        assert_eq!((item, light, leveled), (item_count, light_count, total));
    }
}

#[test]
fn seeds_leveled_items_from_base_containers() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x02f, Some(LEVELED_CRATE), &[ref_arg(3)]), 2.0);
    assert_eq!(
        fixture.call(0x02f, Some(LEVELED_CRATE), &[ref_arg(13)]),
        2.0
    );

    let stack = fixture
        .stacks(LEVELED_CRATE)
        .into_iter()
        .find(|stack| stack.item == LIGHT)
        .expect("base leveled stack");
    assert_eq!(stack.count, 2);
    assert!((stack.condition - 0.25).abs() < 1e-6);
    assert_eq!(stack.leveled_item, Some(LEVELED_SINGLE));
}

#[test]
fn reads_base_actor_barter_gold_and_script_overrides() {
    let mut fixture = fixture();

    assert_eq!(fixture.call(0x108, Some(ACTOR_REF), &[]), 250.0);
    fixture.call(0x107, Some(ACTOR_REF), &[integer(90)]);
    assert_eq!(fixture.call(0x108, Some(ACTOR_REF), &[]), 90.0);
    fixture.call(0x106, Some(ACTOR_REF), &[integer(-10)]);
    assert_eq!(fixture.call(0x108, Some(ACTOR_REF), &[]), 80.0);
}

fn add_and_list_count(fixture: &mut Fixture, reference: u16, count: i32) -> f64 {
    fixture.call(0x002, Some(PLAYER), &[ref_arg(reference), integer(count)]);

    fixture.call(0x02f, Some(PLAYER), &[ref_arg(reference)])
}

fn add_chance_none_leveled_item(fixture: &mut Fixture) -> u16 {
    let each = FormId::from_raw(0x0100_0880);
    let handle = fixture
        .world
        .add_form(each, RecordKind::LeveledItem, 0)
        .expect("eached form");
    let entry = |item| LeveledItemEntry {
        item,
        values: openfnv_data::LeveledItemEntryValues {
            level: 1,
            count: 1,
            extra: 0,
        },
        owner: None,
        condition: None,
    };
    fixture
        .world
        .set_leveled_item(
            handle,
            LeveledItem {
                chance_none: 50,
                flags: 0x02,
                entries: vec![entry(ITEM), entry(WEAPON)],
                ..LeveledItem::default()
            },
        )
        .expect("eached item");

    let index = u16::try_from(fixture.script.references.len() + 1).expect("reference index");
    fixture
        .script
        .references
        .push(ScriptReference::Form { form: each });

    index
}

#[test]
fn applies_chance_globals_and_per_item_count_rolls() {
    let mut fixture = fixture();
    assert_eq!(add_and_list_count(&mut fixture, 16, 1), 0.0);

    fixture
        .shared
        .global_vars
        .globals
        .insert(LEVELED_GLOBAL, 0.0);
    assert_eq!(add_and_list_count(&mut fixture, 16, 1), 1.0);

    let index = add_chance_none_leveled_item(&mut fixture);
    fixture.shared.clock.random = RandomGenerator::with_seed(1);
    fixture.call(0x002, Some(PLAYER), &[ref_arg(index), integer(3)]);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(index)]), 2.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(2)]), 3.0);
    assert_eq!(fixture.call(0x02f, Some(PLAYER), &[ref_arg(4)]), 0.0);
}
