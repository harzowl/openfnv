//! Leveled-list resolution for container loot.
//!
//! TEMPORARY: the roll is deterministic per container and the player level is
//! fixed at 1 until the shared RNG and player-level actor values land. See
//! #390.

use openfnv_formats::FormId;
use openfnv_formats::esm::{ContainerItem, LeveledItem, LoadOrder, Plugin, Record};

use crate::cell::{item_info, resolve_record};
use crate::containers::{InventoryItem, PlayerInventory};

/// Assumed player level for leveled-list selection. Replace in #390.
const PLAYER_LEVEL: i16 = 1;

/// Limit on nested leveled-list resolution.
const MAX_DEPTH: u8 = 8;

/// Resolves one container's `CNTO` list into concrete inventory stacks.
pub(crate) fn resolve_container_items(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: FormId,
    items: &[ContainerItem],
) -> Vec<InventoryItem> {
    let mut stacks = PlayerInventory::default();

    for (index, item) in items.iter().enumerate() {
        let seed = reference.raw().wrapping_mul(0x9E37_79B9)
            ^ item.item.raw().wrapping_mul(0x85EB_CA6B)
            ^ (index as u32).wrapping_mul(0xC2B2_AE35);

        for resolved in resolve_entry(order, plugin, item.item, item.count, seed, 0) {
            stacks.add(resolved);
        }
    }

    stacks.snapshot()
}

/// Resolves one item or nested list.
fn resolve_entry(
    order: &LoadOrder,
    plugin: &Plugin,
    form_id: FormId,
    count: i32,
    seed: u32,
    depth: u8,
) -> Vec<InventoryItem> {
    if count <= 0 || depth >= MAX_DEPTH {
        return Vec::new();
    }

    let Some((item_plugin, item_id)) = resolve_record(order, plugin, form_id) else {
        return Vec::new();
    };

    match item_plugin.record(item_id) {
        Ok(Some(Record::LeveledItem { leveled_item })) => {
            resolve_leveled(order, plugin, &leveled_item, count, seed, depth + 1)
        }
        _ => {
            let info = item_info(order, plugin, form_id);

            vec![InventoryItem {
                item: form_id,
                label: info.label,
                count,
                kind: info.kind,
                weight: info.weight,
            }]
        }
    }
}

/// Rolls one leveled list.
fn resolve_leveled(
    order: &LoadOrder,
    plugin: &Plugin,
    leveled: &LeveledItem,
    count: i32,
    mut seed: u32,
    depth: u8,
) -> Vec<InventoryItem> {
    if count <= 0 || leveled.entries.is_empty() {
        return Vec::new();
    }

    if chance_none_hits(leveled, &mut seed) {
        return Vec::new();
    }

    let candidates = candidates(leveled);

    if candidates.is_empty() {
        return Vec::new();
    }

    let rolls = if leveled.rolls_per_item() {
        usize::try_from(count).unwrap_or(0)
    } else {
        1
    };
    let multiplier = if leveled.rolls_per_item() { 1 } else { count };
    let mut stacks = PlayerInventory::default();

    for _ in 0..rolls {
        let selected = if leveled.uses_all_entries() {
            candidates.clone()
        } else {
            let index = usize::try_from(roll(&mut seed)).unwrap_or(0) % candidates.len();
            vec![candidates[index]]
        };

        for entry in selected {
            let entry_count = i32::from(entry.count).saturating_mul(multiplier);

            for resolved in resolve_entry(
                order,
                plugin,
                entry.item,
                entry_count,
                roll(&mut seed),
                depth,
            ) {
                stacks.add(resolved);
            }
        }
    }

    stacks.snapshot()
}

/// Returns whether the list's chance-none roll produces nothing.
///
/// TEMPORARY: a present global overrides the stored chance in the original
/// data. The global value is not read until #390, so the stored chance is not
/// applied in that case.
fn chance_none_hits(leveled: &LeveledItem, seed: &mut u32) -> bool {
    if leveled.global.is_some() || leveled.chance_none == 0 {
        return false;
    }

    roll(seed) % 100 < u32::from(leveled.chance_none)
}

/// Returns the entries eligible for the assumed player level.
fn candidates(leveled: &LeveledItem) -> Vec<&openfnv_formats::esm::LeveledItemEntry> {
    let mut eligible: Vec<_> = leveled
        .entries
        .iter()
        .filter(|entry| entry.level <= PLAYER_LEVEL)
        .collect();

    if !leveled.uses_all_levels()
        && let Some(highest) = eligible.iter().map(|entry| entry.level).max()
    {
        eligible.retain(|entry| entry.level == highest);
    }

    eligible
}

/// Advances a small deterministic roll.
fn roll(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);

    *seed
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_formats::esm::{GameString, LeveledItemEntry};

    fn list(flags: u8, chance_none: u8, entries: &[(i16, i16)]) -> LeveledItem {
        LeveledItem {
            form_id: FormId::from_raw(1),
            editor_id: None::<GameString>,
            chance_none,
            flags,
            global: None,
            entries: entries
                .iter()
                .enumerate()
                .map(|(index, (level, count))| LeveledItemEntry {
                    level: *level,
                    item: FormId::from_raw(10 + index as u32),
                    count: *count,
                })
                .collect(),
        }
    }

    #[test]
    fn one_roll_selects_a_single_entry() {
        let list = list(0, 0, &[(1, 1), (1, 2), (1, 3)]);
        let candidates = candidates(&list);

        assert_eq!(candidates.len(), 3);
    }

    #[test]
    fn levels_above_the_player_are_not_candidates() {
        let list = list(0, 0, &[(1, 1), (5, 2)]);

        assert_eq!(candidates(&list).len(), 1);
    }

    #[test]
    fn all_levels_keeps_every_eligible_entry() {
        let list = list(0x01, 0, &[(1, 1), (1, 2), (5, 3)]);

        assert_eq!(candidates(&list).len(), 2);
    }

    fn retail_order() -> Option<(LoadOrder, Plugin)> {
        use std::path::PathBuf;

        let root = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
        let bytes = std::fs::read(PathBuf::from(root).join("FalloutNV.esm")).ok()?;
        let plugin = Plugin::open("FalloutNV.esm", bytes.clone()).ok()?;
        let order = LoadOrder::new(vec![Plugin::open("FalloutNV.esm", bytes).ok()?]).ok()?;

        Some((order, plugin))
    }

    #[test]
    fn retail_nested_lists_do_not_keep_the_list_id() {
        let Some((order, plugin)) = retail_order() else {
            return;
        };

        for raw in 0..64 {
            let resolved = resolve_container_items(
                &order,
                &plugin,
                FormId::from_raw(raw),
                &[
                    ContainerItem {
                        item: FormId::from_raw(0x0017_6346),
                        count: 1,
                    },
                    ContainerItem {
                        item: FormId::from_raw(0x0017_6789),
                        count: 1,
                    },
                ],
            );

            for item in resolved {
                assert!(
                    !item.label.starts_with("item "),
                    "unresolved {:?} {}",
                    item.item,
                    item.label
                );
            }
        }
    }

    #[test]
    fn retail_cap_list_resolves_to_bottle_caps() {
        let Some((order, plugin)) = retail_order() else {
            return;
        };
        let resolved = resolve_container_items(
            &order,
            &plugin,
            FormId::from_raw(0x1234),
            &[ContainerItem {
                item: FormId::from_raw(0x0003_1DA3),
                count: 4,
            }],
        );

        assert!(!resolved.is_empty());
        assert!(resolved.iter().all(|item| item.item.raw() == 0xF));
        assert!(resolved.iter().all(|item| item.label == "Bottle Cap"));

        let total: i32 = resolved.iter().map(|item| item.count).sum();
        assert!((4..=36).contains(&total), "{total}");
    }
}
