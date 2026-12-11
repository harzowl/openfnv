//! Leveled-list resolution for container loot.

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::{ContainerItem, LeveledItem, LoadOrder, Plugin, Record};

use crate::cell::{item_info, resolve_record};
use crate::containers::{InventoryItem, PlayerInventory};

/// Session seed for leveled-list rolls.
///
/// The original uses one shared random stream. A per-container seed keeps the
/// loot varied without threading a mutable RNG through the cell loader; the
/// exact shared stream is tracked by #416.
#[derive(Debug, Clone, Copy, Resource)]
pub struct LeveledSeed {
    /// The session's random seed.
    pub value: u64,
}

impl Default for LeveledSeed {
    fn default() -> Self {
        Self {
            value: fastrand::Rng::new().u64(..),
        }
    }
}

/// Limit on nested leveled-list resolution.
const MAX_DEPTH: u8 = 8;

/// Resolves one container's `CNTO` list into concrete inventory stacks.
pub(crate) fn resolve_container_items(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: FormId,
    player_level: u32,
    session_seed: u64,
    items: &[ContainerItem],
) -> Vec<InventoryItem> {
    let mut stacks = PlayerInventory::default();

    for (index, item) in items.iter().enumerate() {
        let seed = session_seed
            ^ u64::from(reference.raw()).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u64::from(item.item.raw()).wrapping_mul(0x85EB_CA6B_2C1B_3D6F)
            ^ (index as u64).wrapping_mul(0xC2B2_AE35_3B7F_4A93);
        let mut rng = fastrand::Rng::with_seed(seed);

        for resolved in resolve_entry(
            order,
            plugin,
            item.item,
            item.count,
            player_level,
            &mut rng,
            0,
        ) {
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
    player_level: u32,
    rng: &mut fastrand::Rng,
    depth: u8,
) -> Vec<InventoryItem> {
    if count <= 0 || depth >= MAX_DEPTH {
        return Vec::new();
    }

    let Some((item_plugin, item_id)) = resolve_record(order, plugin, form_id) else {
        return Vec::new();
    };

    match item_plugin.record(item_id) {
        Ok(Some(Record::LeveledItem { leveled_item })) => resolve_leveled(
            order,
            plugin,
            &leveled_item,
            count,
            player_level,
            rng,
            depth + 1,
        ),
        _ => {
            let info = item_info(order, plugin, form_id);

            vec![InventoryItem {
                item: form_id,
                label: info.label,
                count,
                kind: info.kind,
                weight: info.weight,
                instance: None,
                weapon: None,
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
    player_level: u32,
    rng: &mut fastrand::Rng,
    depth: u8,
) -> Vec<InventoryItem> {
    if count <= 0 || leveled.entries.is_empty() {
        return Vec::new();
    }

    if chance_none_hits(chance_none_value(order, plugin, leveled), rng) {
        return Vec::new();
    }

    let candidates = candidates(leveled, player_level);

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
            let index = rng.usize(..candidates.len());
            vec![candidates[index]]
        };

        for entry in selected {
            let entry_count = i32::from(entry.count).saturating_mul(multiplier);

            for resolved in resolve_entry(
                order,
                plugin,
                entry.item,
                entry_count,
                player_level,
                rng,
                depth,
            ) {
                stacks.add(resolved);
            }
        }
    }

    stacks.snapshot()
}

/// Returns the list's chance-none percentage.
fn chance_none_value(order: &LoadOrder, plugin: &Plugin, leveled: &LeveledItem) -> u32 {
    leveled
        .global
        .and_then(|global| global_chance(order, plugin, global))
        .unwrap_or(u32::from(leveled.chance_none))
        .min(100)
}

/// Returns whether the chance-none roll produces nothing.
fn chance_none_hits(chance: u32, rng: &mut fastrand::Rng) -> bool {
    if chance == 0 {
        return false;
    }

    rng.u32(0..100) < chance
}

/// Reads a chance-none global as a percentage.
fn global_chance(order: &LoadOrder, plugin: &Plugin, global_id: FormId) -> Option<u32> {
    let (global_plugin, local) = resolve_record(order, plugin, global_id)?;

    let Record::Global { global } = global_plugin.record(local).ok().flatten()? else {
        return None;
    };
    let value = global.value?;

    Some(value.round().clamp(0.0, 100.0) as u32)
}

/// Returns the entries eligible for the player level.
fn candidates(
    leveled: &LeveledItem,
    player_level: u32,
) -> Vec<&openfnv_formats::esm::LeveledItemEntry> {
    if leveled.uses_all_entries() {
        return leveled.entries.iter().collect();
    }

    let mut eligible: Vec<_> = leveled
        .entries
        .iter()
        .filter(|entry| entry.level.max(0) as u32 <= player_level)
        .collect();

    if !leveled.uses_all_levels()
        && let Some(highest) = eligible.iter().map(|entry| entry.level).max()
    {
        eligible.retain(|entry| entry.level == highest);
    }

    eligible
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
        let candidates = candidates(&list, 1);

        assert_eq!(candidates.len(), 3);
    }

    #[test]
    fn levels_above_the_player_are_not_candidates() {
        let list = list(0, 0, &[(1, 1), (5, 2)]);

        assert_eq!(candidates(&list, 1).len(), 1);
    }

    #[test]
    fn all_levels_keeps_every_eligible_entry() {
        let list = list(0x01, 0, &[(1, 1), (1, 2), (5, 3)]);

        assert_eq!(candidates(&list, 1).len(), 2);
    }

    #[test]
    fn use_all_ignores_the_level_filter() {
        let list = list(0x04, 0, &[(1, 1), (5, 2), (10, 3)]);

        assert_eq!(candidates(&list, 1).len(), 3);
    }

    #[test]
    fn chance_none_can_skip_the_list() {
        let mut rng = fastrand::Rng::with_seed(7);

        assert!(!chance_none_hits(0, &mut rng));
        assert!(chance_none_hits(100, &mut rng));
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
                1,
                0x1234_5678,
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
            1,
            0x1234_5678,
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
