//! The first inventory panel, equipment and item use.

use bevy::prelude::*;
use openfnv_engine::InventoryOverlay;
use openfnv_formats::FormId;

use crate::cell::{PluginLoadOrder, item_info};
use crate::containers::{InventoryItem, InventoryKind, PlayerInventory};

/// TEMPORARY: assumed health restored by one stimpak. Replace it with the
/// `ALCH` restore-health effect in #368.
const STIMPAK_HEAL: f32 = 25.0;

/// TEMPORARY: debug self-damage from `K`. Remove with #118.
const DEBUG_DAMAGE: f32 = 25.0;

/// TEMPORARY: debug stimpak base from `FalloutNV.esm`. Remove with #118.
const DEBUG_STIMPAK: FormId = FormId::from_raw(0x0001_5169);

/// TEMPORARY: debug 10mm pistol base from `FalloutNV.esm`. Remove with #118.
const DEBUG_PISTOL: FormId = FormId::from_raw(0x0000_434F);

/// TEMPORARY: debug 10mm ammo base from `FalloutNV.esm`. Remove with #118.
const DEBUG_AMMO: FormId = FormId::from_raw(0x0000_4241);

/// TEMPORARY: debug leather armor base from `FalloutNV.esm`. Remove with #118.
const DEBUG_ARMOR: FormId = FormId::from_raw(0x0002_0423);

/// TEMPORARY: player health for the first item-use slice. Source the actor
/// value in #368 instead of assuming `100/100`.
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
            current: 100.0,
            max: 100.0,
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

    /// Returns whether health has reached zero.
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }
}

/// Currently equipped items.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct Equipment {
    /// Equipped weapon.
    pub weapon: Option<FormId>,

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

/// Registers the inventory panel and item use.
pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerHealth>()
            .init_resource::<Equipment>()
            .init_resource::<InventorySelection>()
            .init_resource::<InventoryNotice>()
            .add_systems(
                Update,
                (give_debug_items, toggle, select, use_selected, sync_panel),
            );
    }
}

/// TEMPORARY: adds one stimpak stack and one pistol for UI testing. Remove
/// with #118.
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
    add_debug_item(&mut inventory, order.as_deref(), DEBUG_ARMOR, 1);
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

/// Selects an item with the number keys.
fn select(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    panel: Option<Res<InventoryOverlay>>,
    mut selection: ResMut<InventorySelection>,
) {
    let (Some(keys), Some(panel)) = (keys, panel) else {
        return;
    };

    if !panel.visible {
        return;
    }

    const DIGITS: [(KeyCode, usize); 9] = [
        (KeyCode::Digit1, 0),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
        (KeyCode::Digit5, 4),
        (KeyCode::Digit6, 5),
        (KeyCode::Digit7, 6),
        (KeyCode::Digit8, 7),
        (KeyCode::Digit9, 8),
    ];

    for (key, index) in DIGITS {
        if keys.just_pressed(key) {
            selection.index = index;
        }
    }
}

/// Uses or equips the selected item with `U`, or takes debug damage with `K`.
fn use_selected(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    panel: Option<Res<InventoryOverlay>>,
    mut inventory: ResMut<PlayerInventory>,
    mut health: ResMut<PlayerHealth>,
    mut equipment: ResMut<Equipment>,
    selection: Res<InventorySelection>,
    mut notice: ResMut<InventoryNotice>,
) {
    let Some(keys) = keys else {
        return;
    };

    if keys.just_pressed(KeyCode::KeyK) {
        health.apply_damage(DEBUG_DAMAGE);
        notice.text = Some(format!("Took {DEBUG_DAMAGE:.0} debug damage"));
    }

    let Some(panel) = panel else {
        return;
    };

    if !panel.visible || !keys.just_pressed(KeyCode::KeyU) {
        return;
    }

    let Some(stack) = inventory.nth(selection.index).cloned() else {
        notice.text = Some("No item selected".to_string());

        return;
    };

    use_stack(
        stack,
        &mut inventory,
        &mut health,
        &mut equipment,
        &mut notice,
    );
}

/// Uses or equips one selected stack.
fn use_stack(
    stack: InventoryItem,
    inventory: &mut PlayerInventory,
    health: &mut PlayerHealth,
    equipment: &mut Equipment,
    notice: &mut InventoryNotice,
) {
    match stack.kind {
        InventoryKind::Weapon => {
            equipment.weapon = Some(stack.item);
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
            health.current = (health.current + STIMPAK_HEAL).min(health.max);
            notice.text = Some(format!("Used {}", stack.label));
        }
        InventoryKind::Other => {
            notice.text = Some(format!("{} cannot be used", stack.label));
        }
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
    lines.push(format!(
        "Apparel: {}",
        equipped_label(&inventory, equipment.apparel)
    ));
    lines.push(String::new());

    for (index, item) in inventory.stacks().enumerate() {
        let selected = if index == selection.index { ">" } else { " " };
        let equipped =
            if equipment.weapon == Some(item.item) || equipment.apparel == Some(item.item) {
                " *"
            } else {
                ""
            };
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
    lines.push("1-9 select  U use/equip  K damage  G debug items  I close".to_string());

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
