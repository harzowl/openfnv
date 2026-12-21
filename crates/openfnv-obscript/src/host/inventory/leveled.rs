//! Leveled item list resolution for inventory commands.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::LeveledItemEntry;
use openfnv_world::World;

use crate::InventoryStack;
use crate::random::RandomGenerator;

/// Selection quantity chosen from one leveled-list entry.
#[derive(Debug, Clone, Copy)]
struct SelectionQuantity {
    /// Selection quantity.
    count: i32,
}

impl std::ops::Deref for SelectionQuantity {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.count
    }
}

/// One leveled-list selection result.
struct Selection {
    /// Resolved item or nested leveled-list form.
    item: FormId,

    /// Selection quantity.
    quantity: SelectionQuantity,

    /// Source entry carrying extra ownership and condition data.
    entry: LeveledItemEntry,
}

impl std::ops::Deref for Selection {
    type Target = SelectionQuantity;

    fn deref(&self) -> &Self::Target {
        &self.quantity
    }
}

/// Mutable resolver over one world, global overrides and random stream.
pub(super) struct LeveledContext<'a> {
    /// World providing leveled-list, global and item forms.
    pub(super) world: &'a World,

    /// Script global overrides consulted for chance globals.
    pub(super) globals: &'a BTreeMap<FormId, f32>,

    /// Shared script random stream.
    pub(super) random: &'a mut RandomGenerator,
}

impl LeveledContext<'_> {
    /// Resolves one leveled item list into concrete inventory stacks.
    pub(super) fn resolve(
        &mut self,
        form: FormId,
        level: u32,
        count: i32,
        source: FormId,
    ) -> Vec<InventoryStack> {
        let mut out = Vec::new();
        self.resolve_into(form, level, count, source, &mut out);

        out
    }

    /// Resolves one list into `out`, recursively expanding nested lists.
    fn resolve_into(
        &mut self,
        form: FormId,
        level: u32,
        count: i32,
        source: FormId,
        out: &mut Vec<InventoryStack>,
    ) {
        let Some(list) = self.world.leveled_item_by_form(form).cloned() else {
            return;
        };
        let as_level = level.max(1);
        let count = count.max(0);

        if count == 0 {
            return;
        }

        let mut selected = Vec::new();

        if list.calculates_each_item() {
            for _ in 0..count {
                if let Some(selection) = self.select_entry(&list, as_level) {
                    self.append_selection(&selection, as_level, source, &mut selected);
                }
            }
        } else {
            self.select_once(&list, as_level, count, source, &mut selected);
        }

        out.extend(selected);
    }

    /// Selects one roll or every entry depending on the list's Use All flag.
    fn select_once(
        &mut self,
        list: &openfnv_data::LeveledItem,
        level: u32,
        count: i32,
        source: FormId,
        out: &mut Vec<InventoryStack>,
    ) {
        if list.uses_all_entries() {
            if self.roll_missed(list) {
                return;
            }

            for entry in &list.entries {
                let selection = Selection {
                    item: entry.item,
                    quantity: SelectionQuantity {
                        count: i32::from(entry.count),
                    },
                    entry: entry.clone(),
                };
                self.append_selection(&selection, level, source, out);
            }
        } else if let Some(selection) = self.select_entry(list, level) {
            self.append_selection(&selection, level, source, out);
        }

        for stack in out.iter_mut() {
            stack.count = stack.count.saturating_mul(count);
        }
    }

    /// Appends one selection as a stack or nested leveled expansion.
    fn append_selection(
        &mut self,
        selection: &Selection,
        level: u32,
        source: FormId,
        out: &mut Vec<InventoryStack>,
    ) {
        if selection.item.raw() == 0 || selection.count <= 0 {
            return;
        }

        if self.world.leveled_item_by_form(selection.item).is_some() {
            self.resolve_into(selection.item, level, selection.count, source, out);

            return;
        }

        if self.world.item_by_form(selection.item).is_none() {
            return;
        }

        out.push(
            InventoryStack::builder()
                .item(selection.item)
                .count(selection.count)
                .condition(selection.entry.condition.unwrap_or(1.0))
                .equipped(false)
                .owner(selection.entry.owner)
                .leveled_item(Some(source))
                .build(),
        );
    }

    /// Runs one leveled-list selection roll against the supplied level.
    fn select_entry(&mut self, list: &openfnv_data::LeveledItem, level: u32) -> Option<Selection> {
        if self.roll_missed(list) {
            return None;
        }

        let minimum = self.minimum_level(list, level);
        let level = i32::try_from(level).unwrap_or(i32::MAX);
        let mut choices = 0u32;
        let mut first = 0usize;
        let mut last_level = 0i32;
        let mut found = false;

        for (index, entry) in list.entries.iter().enumerate() {
            let entry_level = i32::from(entry.level);

            if entry_level > level {
                break;
            }

            if entry_level > last_level && (last_level == 0 || !found) {
                if entry_level >= minimum {
                    found = true;
                }

                choices = 1;
                first = index;
                last_level = entry_level;
            } else {
                choices = choices.saturating_add(1);
            }
        }

        if !found || choices == 0 {
            return None;
        }

        let pick = self.random.unsigned_below(choices) as usize;
        let entry = list.entries.get(first.saturating_add(pick))?.clone();

        Some(Selection {
            item: entry.item,
            quantity: SelectionQuantity {
                count: i32::from(entry.count),
            },
            entry,
        })
    }

    /// Returns whether the list's chance-none roll suppresses this selection.
    fn roll_missed(&mut self, list: &openfnv_data::LeveledItem) -> bool {
        let chance = self.chance_none(list);

        if chance == 0 {
            return false;
        }

        self.random.unsigned_below(100) < u32::from(chance)
    }

    /// Reads the list's chance-none value from its global or fixed byte.
    fn chance_none(&self, list: &openfnv_data::LeveledItem) -> u8 {
        if let Some(form) = list.chance_global
            && let Some(value) = self.global_value(form)
            && value.is_finite()
        {
            return value.trunc().clamp(0.0, 100.0) as u8;
        }

        list.chance_none
    }

    /// Returns the lowest eligible entry level for a selection level.
    fn minimum_level(&self, list: &openfnv_data::LeveledItem, selection: u32) -> i32 {
        let selection = i32::try_from(selection).unwrap_or(i32::MAX);

        if !list.calculates_all_below() {
            return selection;
        }

        let difference = self
            .world
            .game_setting_int("iLevItemLevelDifferenceMax")
            .unwrap_or(0);

        if difference == 0 {
            -1
        } else {
            selection.saturating_sub(difference)
        }
    }

    /// Reads one global value from script overrides or the loaded world.
    fn global_value(&self, form: FormId) -> Option<f32> {
        if let Some(value) = self.globals.get(&form) {
            return Some(*value);
        }

        let handle = self.world.form(form)?;

        self.world.global_data(handle).map(|global| global.value)
    }
}
