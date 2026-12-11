//! The first inventory panel, equipment and item use.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::InventoryOverlay;
use openfnv_formats::FormId;

use crate::aid::{ActiveAidEffects, AidResult, apply_aid, tick_aid_effects};
use crate::cell::{PluginLoadOrder, item_info};
use crate::containers::{InventoryItem, InventoryKind, PlayerInventory};

/// TEMPORARY: debug self-damage from `K`. Remove with #118.
const DEBUG_DAMAGE: f32 = 25.0;

/// TEMPORARY: debug stimpak base from `FalloutNV.esm`. Remove with #118.
const DEBUG_STIMPAK: FormId = FormId::from_raw(0x0001_5169);

/// TEMPORARY: debug 10mm pistol base from `FalloutNV.esm`. Remove with #118.
const DEBUG_PISTOL: FormId = FormId::from_raw(0x0000_434F);

/// TEMPORARY: debug 10mm ammo base from `FalloutNV.esm`. Remove with #118.
const DEBUG_AMMO: FormId = FormId::from_raw(0x0000_4241);

/// TEMPORARY: debug 10mm hollow-point ammo from `FalloutNV.esm`. Remove with #118.
const DEBUG_HP_AMMO: FormId = FormId::from_raw(0x0013_E43B);

/// TEMPORARY: debug leather armor base from `FalloutNV.esm`. Remove with #118.
const DEBUG_ARMOR: FormId = FormId::from_raw(0x0002_0423);

/// TEMPORARY: debug Bighorner Steak base from `FalloutNV.esm`. Remove with #118.
const DEBUG_STEAK: FormId = FormId::from_raw(0x0017_5AA8);

/// Player health, initialised from the derived actor value when the player
/// base loads.
#[derive(Debug, Clone, Copy, Resource)]
pub struct PlayerHealth {
    /// Current health.
    pub current: f32,

    /// Maximum health.
    pub max: f32,
}

impl Default for PlayerHealth {
    fn default() -> Self {
        Self {
            current: 0.0,
            max: 0.0,
        }
    }
}

impl PlayerHealth {
    /// Applies damage and returns the health actually removed.
    pub fn apply_damage(&mut self, damage: f32) -> f32 {
        let before = self.current;
        self.current = (self.current - damage.max(0.0)).max(0.0);

        before - self.current
    }

    /// Returns whether health has reached zero after initialisation.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.max > 0.0 && self.current <= 0.0
    }
}

/// Currently equipped items.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct Equipment {
    /// Equipped weapon instance.
    pub weapon: Option<u64>,

    /// Equipped apparel.
    pub apparel: Option<FormId>,
}

/// Item index selected in the panel.
#[derive(Debug, Clone, Copy, Default, Resource)]
struct InventorySelection {
    index: usize,
}

/// Last inventory action message.
#[derive(Debug, Clone, Default, Resource)]
struct InventoryNotice {
    text: Option<String>,
}

/// Resources used by one selected-item action.
#[derive(SystemParam)]
struct ItemUseInput<'w> {
    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Player inventory.
    inventory: ResMut<'w, PlayerInventory>,

    /// Player health.
    health: ResMut<'w, PlayerHealth>,

    /// Equipped items.
    equipment: ResMut<'w, Equipment>,

    /// Timed aid effects.
    active: ResMut<'w, ActiveAidEffects>,

    /// Selected item index.
    selection: Res<'w, InventorySelection>,

    /// Last action message.
    notice: ResMut<'w, InventoryNotice>,
}

/// Registers the inventory panel and item use.
pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerHealth>()
            .init_resource::<ActiveAidEffects>()
            .init_resource::<Equipment>()
            .init_resource::<InventorySelection>()
            .init_resource::<InventoryNotice>()
            .add_systems(
                Update,
                (
                    give_debug_items,
                    toggle,
                    select,
                    tick_aid_effects,
                    use_selected,
                    sync_panel,
                ),
            );
    }
}

/// TEMPORARY: adds the debug item set for UI testing. Remove with #118.
fn give_debug_items(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    order: Option<Res<PluginLoadOrder>>,
    mut inventory: ResMut<PlayerInventory>,
    mut notice: ResMut<InventoryNotice>,
) {
    let Some(keys) = keys else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyG) {
        return;
    }

    add_debug_item(&mut inventory, order.as_deref(), DEBUG_STIMPAK, 2);
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_PISTOL, 1);
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_AMMO, 48);
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_HP_AMMO, 12);
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_ARMOR, 1);
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_STEAK, 1);
    notice.text = Some("Debug items added".to_string());
}

/// Adds one debug stack with its data-driven label, kind and weight.
fn add_debug_item(
    inventory: &mut PlayerInventory,
    order: Option<&PluginLoadOrder>,
    item: FormId,
    count: i32,
) {
    let Some(order) = order else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };
    let info = item_info(order.order.as_ref(), plugin, item);

    inventory.add(InventoryItem {
        item,
        label: info.label,
        count,
        kind: info.kind,
        weight: info.weight,
        instance: None,
        weapon: None,
    });
}

/// Opens and closes the panel with `I`.
fn toggle(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut panel: Option<ResMut<InventoryOverlay>>,
    mut selection: ResMut<InventorySelection>,
) {
    let (Some(keys), Some(panel)) = (keys, panel.as_mut()) else {
        return;
    };

    if keys.just_pressed(KeyCode::KeyI) {
        panel.visible = !panel.visible;
        selection.index = 0;
    }
}

/// Selects an item with the arrow keys.
fn select(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    panel: Option<Res<InventoryOverlay>>,
    inventory: Res<PlayerInventory>,
    mut selection: ResMut<InventorySelection>,
) {
    let (Some(keys), Some(panel)) = (keys, panel) else {
        return;
    };

    if !panel.visible {
        return;
    }

    let last = inventory.stacks().count().saturating_sub(1);

    if keys.just_pressed(KeyCode::ArrowDown) {
        selection.index = (selection.index + 1).min(last);
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        selection.index = selection.index.saturating_sub(1);
    }
}

/// Uses or equips the selected item with `U`, or takes debug damage with `K`.
fn use_selected(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    panel: Option<Res<InventoryOverlay>>,
    mut input: ItemUseInput,
) {
    let Some(keys) = keys else {
        return;
    };

    if keys.just_pressed(KeyCode::KeyK) {
        input.health.apply_damage(DEBUG_DAMAGE);
        input.notice.text = Some(format!("Took {DEBUG_DAMAGE:.0} debug damage"));
    }

    // TEMPORARY: debug weapon-condition keys. Remove with #118.
    if keys.just_pressed(KeyCode::KeyJ) {
        let _ = set_weapon_condition(&mut input.inventory, input.equipment.weapon, |condition| {
            (condition - 0.25).max(0.0)
        });
        input.notice.text = Some("Weapon damaged".to_string());
    }

    if keys.just_pressed(KeyCode::KeyL) {
        let _ = set_weapon_condition(&mut input.inventory, input.equipment.weapon, |_| 1.0);
        input.notice.text = Some("Weapon repaired".to_string());
    }

    let Some(panel) = panel else {
        return;
    };

    if !panel.visible || !keys.just_pressed(KeyCode::KeyU) {
        return;
    }

    let Some(stack) = input.inventory.nth(input.selection.index).cloned() else {
        input.notice.text = Some("No item selected".to_string());

        return;
    };

    use_stack(
        stack,
        input.order.as_deref(),
        &mut input.inventory,
        &mut input.health,
        &mut input.equipment,
        &mut input.active,
        &mut input.notice,
    );
}

/// Uses or equips one selected stack.
fn use_stack(
    stack: InventoryItem,
    order: Option<&PluginLoadOrder>,
    inventory: &mut PlayerInventory,
    health: &mut PlayerHealth,
    equipment: &mut Equipment,
    active: &mut ActiveAidEffects,
    notice: &mut InventoryNotice,
) {
    match stack.kind {
        InventoryKind::Weapon => {
            let Some(instance) = stack.instance else {
                notice.text = Some("Weapon has no instance".to_string());

                return;
            };

            equipment.weapon = Some(instance);
            notice.text = Some(format!("Equipped {}", stack.label));
        }
        InventoryKind::Apparel => {
            equipment.apparel = Some(stack.item);
            notice.text = Some(format!("Equipped {}", stack.label));
        }
        InventoryKind::Aid => {
            if health.is_dead() {
                notice.text = Some("You are dead".to_string());

                return;
            }

            if health.current >= health.max {
                notice.text = Some("Health is already full".to_string());

                return;
            }

            inventory.consume_one(stack.item);

            let result = apply_aid(order, stack.item, health, active);
            notice.text = Some(aid_notice(&stack.label, result));
        }
        InventoryKind::Other => {
            notice.text = Some(format!("{} cannot be used", stack.label));
        }
    }
}

/// Changes the equipped weapon's condition and returns a notice.
fn set_weapon_condition(
    inventory: &mut PlayerInventory,
    instance: Option<u64>,
    change: impl FnOnce(f32) -> f32,
) -> String {
    let Some(instance) = instance else {
        return "No equipped weapon".to_string();
    };
    let Some(item) = inventory.weapon_mut(instance) else {
        return "No equipped weapon".to_string();
    };
    let Some(state) = item.weapon.as_mut() else {
        return "No equipped weapon".to_string();
    };

    state.condition = change(state.condition).clamp(0.0, 1.0);

    format!("Weapon condition {:.0}%", state.condition * 100.0)
}

/// Returns the notice for one used aid item.
fn aid_notice(label: &str, result: AidResult) -> String {
    if result.timed_seconds > 0.0 {
        format!(
            "Used {label} (+{:.0} over {:.0}s)",
            result.restored, result.timed_seconds
        )
    } else if result.restored > 0.0 {
        format!("Used {label} (+{:.0})", result.restored)
    } else {
        format!("Used {label}")
    }
}

/// Returns an equipped item's label, or `--`.
fn equipped_label(inventory: &PlayerInventory, item: Option<FormId>) -> &str {
    item.and_then(|id| inventory.stacks().find(|stack| stack.item == id))
        .map_or("--", |stack| stack.label.as_str())
}

/// Rebuilds the panel text.
fn sync_panel(
    inventory: Res<PlayerInventory>,
    equipment: Res<Equipment>,
    selection: Res<InventorySelection>,
    notice: Res<InventoryNotice>,
    mut panel: Option<ResMut<InventoryOverlay>>,
) {
    let Some(panel) = panel.as_mut() else {
        return;
    };

    let mut lines = vec![format!("Carry weight {:.1}", inventory.total_weight())];

    if let Some(instance) = equipment.weapon
        && let Some(item) = inventory.weapon(instance)
        && let Some(state) = item.weapon
    {
        lines.push(format!("Weapon condition {:.0}%", state.condition * 100.0));
    }

    lines.push(format!(
        "Apparel: {}",
        equipped_label(&inventory, equipment.apparel)
    ));
    lines.push(String::new());

    for (index, item) in inventory.stacks().enumerate() {
        let selected = if index == selection.index { ">" } else { " " };
        let equipped = match item.kind {
            InventoryKind::Weapon => equipment.weapon == item.instance,
            InventoryKind::Apparel => equipment.apparel == Some(item.item),
            _ => false,
        };
        let equipped = if equipped { " *" } else { "" };
        lines.push(format!(
            "{selected} {}. {} x{} [{:?}] {:.1}wt{equipped}",
            index + 1,
            item.label,
            item.count,
            item.kind,
            item.weight * item.count as f32
        ));
    }

    lines.push(String::new());
    lines
        .push("Up/Down select  U use/equip  J/L condition  K damage  G items  I close".to_string());

    if let Some(notice) = &notice.text {
        lines.push(notice.clone());
    }

    panel.lines = lines;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_clamps_at_zero_and_marks_death() {
        let mut health = PlayerHealth {
            current: 30.0,
            max: 100.0,
        };

        assert_eq!(health.apply_damage(10.0), 10.0);
        assert!(!health.is_dead());
        assert_eq!(health.apply_damage(50.0), 20.0);
        assert!(health.is_dead());
    }
}
