//! Magazine and reload tests.

use super::*;
use crate::containers::InventoryKind;

const PISTOL: u32 = 0x0000_434F;
const AMMO: u32 = 0x0000_4241;
const HP_AMMO: u32 = 0x0013_E43B;

fn retail_order() -> Option<PluginLoadOrder> {
    let root = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let bytes = std::fs::read(std::path::Path::new(&root).join("FalloutNV.esm")).ok()?;
    let plugin = openfnv_formats::esm::Plugin::open("FalloutNV.esm", bytes).ok()?;
    let order = openfnv_formats::esm::LoadOrder::new(vec![plugin]).ok()?;

    Some(PluginLoadOrder {
        order: std::sync::Arc::new(order),
    })
}

fn pistol_ammo(magazine: u32) -> PlayerAmmo {
    PlayerAmmo {
        instance: None,
        weapon: Some(FormId::from_raw(PISTOL)),
        ammo: Some(FormId::from_raw(AMMO)),
        magazine,
        capacity: 12,
    }
}

fn inventory_with(items: &[(u32, i32)]) -> PlayerInventory {
    let mut inventory = PlayerInventory::default();

    for (item, count) in items {
        inventory.add(rounds(FormId::from_raw(*item), *count));
    }

    inventory
}

fn rounds(item: FormId, count: i32) -> InventoryItem {
    InventoryItem {
        item,
        label: format!("item {:08x}", item.raw()),
        count,
        kind: InventoryKind::Other,
        weight: 0.0,
        instance: None,
        weapon: None,
    }
}

fn retail_case(count: i32) -> Option<(PluginLoadOrder, PlayerInventory)> {
    let order = retail_order()?;
    let mut inventory = PlayerInventory::default();
    inventory.add(rounds(FormId::from_raw(AMMO), count));

    Some((order, inventory))
}

#[test]
fn loading_draws_rounds_from_the_inventory() {
    let Some((order, mut inventory)) = retail_case(48) else {
        return;
    };

    let ammo = load_magazine(&order, FormId::from_raw(PISTOL), &mut inventory)
        .expect("10mm pistol resolves");

    assert_eq!(ammo.magazine, 12);
    assert_eq!(ammo.capacity, 12);
    assert_eq!(ammo.ammo, Some(FormId::from_raw(AMMO)));
    assert_eq!(inventory.count_of(FormId::from_raw(AMMO)), 36);
}

#[test]
fn unloading_returns_rounds_to_the_inventory() {
    let Some((order, mut inventory)) = retail_case(36) else {
        return;
    };
    let ammo = PlayerAmmo {
        instance: None,
        weapon: Some(FormId::from_raw(PISTOL)),
        ammo: Some(FormId::from_raw(AMMO)),
        magazine: 9,
        capacity: 12,
    };

    unload_magazine(&order, ammo, &mut inventory);

    assert_eq!(inventory.count_of(FormId::from_raw(AMMO)), 45);
}

#[test]
fn the_first_carried_ammo_type_wins() {
    let mut inventory = PlayerInventory::default();
    inventory.add(rounds(FormId::from_raw(HP_AMMO), 4));

    let selected = select_ammo(
        &[FormId::from_raw(AMMO), FormId::from_raw(HP_AMMO)],
        &inventory,
    );

    assert_eq!(selected, Some(FormId::from_raw(HP_AMMO)));
}

#[test]
fn ammo_swap_cycles_to_the_next_carried_type() {
    let mut inventory = PlayerInventory::default();
    inventory.add(rounds(FormId::from_raw(AMMO), 1));
    inventory.add(rounds(FormId::from_raw(HP_AMMO), 2));

    let candidates = [FormId::from_raw(AMMO), FormId::from_raw(HP_AMMO)];

    assert_eq!(
        next_ammo(&candidates, Some(FormId::from_raw(AMMO)), &inventory),
        Some(FormId::from_raw(HP_AMMO))
    );
    assert_eq!(
        next_ammo(&candidates, Some(FormId::from_raw(HP_AMMO)), &inventory),
        Some(FormId::from_raw(AMMO))
    );
}

#[test]
fn swapping_ammo_returns_the_old_rounds_and_loads_the_new_type() {
    let Some(order) = retail_order() else {
        return;
    };
    let mut inventory = inventory_with(&[(AMMO, 10), (HP_AMMO, 5)]);
    let mut ammo = pistol_ammo(3);

    assert_eq!(swap_ammo(&order, &mut ammo, &mut inventory), "Reloaded 5");
    assert_eq!(ammo.ammo, Some(FormId::from_raw(HP_AMMO)));
    assert_eq!(ammo.magazine, 5);
    assert_eq!(inventory.count_of(FormId::from_raw(AMMO)), 13);
    assert_eq!(inventory.count_of(FormId::from_raw(HP_AMMO)), 0);
}

#[test]
fn an_empty_magazine_reloads_from_the_inventory() {
    let Some((order, mut inventory)) = retail_case(5) else {
        return;
    };
    let mut ammo = pistol_ammo(0);

    assert_eq!(
        reload_magazine(&order, &mut ammo, &mut inventory),
        "Reloaded 5"
    );
    assert_eq!(ammo.magazine, 5);
    assert_eq!(inventory.count_of(FormId::from_raw(AMMO)), 0);
}

#[test]
fn reload_takes_only_the_missing_rounds() {
    let mut inventory = inventory_with(&[(AMMO, 10)]);
    let mut ammo = pistol_ammo(8);

    let take = fill_magazine(ammo.ammo, ammo.capacity - ammo.magazine, &mut inventory);
    ammo.magazine += take;

    assert_eq!(ammo.magazine, 12);
    assert_eq!(inventory.count_of(FormId::from_raw(AMMO)), 6);
}
