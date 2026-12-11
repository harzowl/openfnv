//! Interaction, container and inventory tests.

use super::*;

fn item(id: u32, count: i32) -> InventoryItem {
    InventoryItem {
        item: FormId::from_raw(id),
        label: format!("item-{id}"),
        count,
        kind: InventoryKind::Other,
        weight: 0.0,
        instance: None,
        weapon: None,
    }
}

fn weapon(id: u32, instance: Option<u64>) -> InventoryItem {
    InventoryItem {
        item: FormId::from_raw(id),
        label: "weapon".to_string(),
        count: 1,
        kind: InventoryKind::Weapon,
        weight: 10.0,
        instance,
        weapon: Some(WeaponState {
            condition: 0.75,
            ammo: Some(FormId::from_raw(2)),
            magazine: 4,
            capacity: 12,
            mods: [None; 3],
        }),
    }
}

fn saved() -> (ContainerResetState, FormId) {
    let id = FormId::from_raw(7);
    let mut reset = ContainerResetState::default();
    reset.save(id, Vec::new(), true, 10.0, false);

    (reset, id)
}

#[test]
fn saved_container_expires_after_the_interval() {
    let (mut reset, id) = saved();
    assert!(reset.take(id, 81.9).is_some());

    let (mut reset, id) = saved();
    assert!(reset.take(id, 82.0).is_none());
}

#[test]
fn never_reset_zones_keep_saved_state() {
    let id = FormId::from_raw(9);
    let mut reset = ContainerResetState::default();
    reset.save(id, Vec::new(), true, 10.0, true);

    assert!(reset.take(id, 10_000.0).is_some());
}

#[test]
fn inventory_consumes_one_unit_and_drops_empty_stacks() {
    let mut inventory = PlayerInventory::default();
    inventory.add(item(1, 2));

    inventory.consume_one(FormId::from_raw(1));
    assert_eq!(inventory.nth(0).map(|item| item.count), Some(1));

    inventory.consume_one(FormId::from_raw(1));
    assert!(inventory.nth(0).is_none());
}

#[test]
fn inventory_merges_stacks_and_counts() {
    let mut inventory = PlayerInventory::default();
    inventory.add(item(1, 2));
    inventory.add(item(1, 3));
    inventory.add(item(2, 1));

    assert_eq!(inventory.total(), 6);
    assert_eq!(inventory.stacks().count(), 2);
}

#[test]
fn weapons_keep_separate_instances() {
    let mut inventory = PlayerInventory::default();
    inventory.add(weapon(1, None));
    inventory.add(weapon(1, None));

    let ids: Vec<u64> = inventory
        .stacks()
        .filter_map(|item| item.instance)
        .collect();

    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert_eq!(inventory.stacks().count(), 2);
}

#[test]
fn weapon_instances_survive_restore() {
    let item = weapon(1, Some(42));
    let mut inventory = PlayerInventory::default();
    inventory.restore(vec![item.clone()]);

    let restored = inventory.weapon(42).expect("instance restored");

    assert_eq!(restored.weapon, item.weapon);
}

#[test]
fn inventory_sums_unit_weight_times_count() {
    let mut inventory = PlayerInventory::default();
    inventory.add(InventoryItem {
        weight: 1.5,
        ..item(1, 2)
    });
    inventory.add(item(2, 3));

    assert_eq!(inventory.total_weight(), 3.0);
}
