//! Worn armor, glove addon and held weapon model selection.

use openfnv_core::FormId;
use openfnv_data::{ArmorAddon, Item, ItemKind};
use openfnv_world::World;

use crate::placement::{ActorPartKind, BoneAttachment, RaceActorPart, is_renderable_actor_model};

/// Biped slots covering the head or hair for hair-mesh selection.
const HEAD_COVER_SLOTS: u32 = (1 << 0) | (1 << 1) | (1 << 9) | (1 << 10) | (1 << 14);

/// Worn equipment parts and the biped slots they replace.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WornEquipment {
    /// Worn armor, addon and held-weapon parts in selection order.
    pub parts: Vec<RaceActorPart>,

    /// Biped slot bits occupied by worn equipment.
    pub occupied_slots: u32,
}

impl WornEquipment {
    /// Returns whether worn headwear changes the selected hair mesh.
    #[must_use]
    pub const fn wearing_headgear(&self) -> bool {
        self.occupied_slots & HEAD_COVER_SLOTS != 0
    }

    /// Returns whether worn equipment replaces one biped slot.
    #[must_use]
    pub const fn occupies(&self, slot: u8) -> bool {
        slot < 32 && self.occupied_slots & (1u32 << slot) != 0
    }

    /// Removes race body parts whose biped slot worn equipment replaces.
    #[must_use]
    pub fn filter_replaced(&self, parts: Vec<RaceActorPart>) -> Vec<RaceActorPart> {
        parts
            .into_iter()
            .filter(|part| part.biped_slot.is_none_or(|slot| !self.occupies(slot)))
            .collect()
    }
}

/// Returns renderable worn equipment and replaced slots for an actor base.
#[must_use]
pub fn actor_equipment(world: &World, actor: FormId, female: bool) -> WornEquipment {
    let Some(base) = world.actor_base_by_form(actor) else {
        return WornEquipment::default();
    };
    let items: Vec<FormId> = base
        .items
        .iter()
        .filter(|entry| entry.count > 0)
        .map(|entry| entry.item)
        .collect();

    equipment_for_items(world, &items, female, base.model.as_deref())
}

/// Returns renderable worn equipment parts for an actor base's default inventory.
#[must_use]
pub fn actor_equipment_parts(world: &World, actor: FormId, female: bool) -> Vec<RaceActorPart> {
    actor_equipment(world, actor, female).parts
}

/// Selects non-conflicting worn armor, addon models, replaced slots and the first held weapon.
#[must_use]
pub fn equipment_for_items(
    world: &World,
    items: &[FormId],
    female: bool,
    skeleton: Option<&str>,
) -> WornEquipment {
    let mut equipment = WornEquipment::default();
    let mut addon_lists = Vec::new();
    let mut weapon_selected = false;

    for item_form in items {
        let Some(item) = world.item_by_form(*item_form) else {
            continue;
        };

        let addons = match item.kind {
            ItemKind::Armor => select_armor_item(world, item, female, &mut equipment),
            ItemKind::Weapon if !weapon_selected => {
                weapon_selected = push_weapon_part(item, skeleton, &mut equipment.parts);

                None
            }
            _ => None,
        };

        if let Some(addons) = addons {
            addon_lists.push(addons);
        }
    }

    for addons in addon_lists {
        apply_armor_addons(world, &addons, female, &mut equipment);
    }

    equipment
}

/// Returns renderable worn equipment parts for an explicit item list.
#[must_use]
pub fn equipment_parts_for_items(
    world: &World,
    items: &[FormId],
    female: bool,
    skeleton: Option<&str>,
) -> Vec<RaceActorPart> {
    equipment_for_items(world, items, female, skeleton).parts
}

/// Selects one armor item's main model and returns its addon list when accepted.
fn select_armor_item(
    world: &World,
    item: &Item,
    female: bool,
    equipment: &mut WornEquipment,
) -> Option<Vec<FormId>> {
    if item.biped_slots != 0 && equipment.occupied_slots & item.biped_slots != 0 {
        return None;
    }

    let before = equipment.parts.len();

    push_equipment_model(&mut equipment.parts, armor_model(item, female));

    if equipment.parts.len() > before {
        equipment.occupied_slots |= item.biped_slots;
    }

    let addons = item
        .biped_model_list
        .and_then(|list_form| world.form_list_by_form(list_form))
        .map(|list| list.forms.clone())
        .unwrap_or_default();

    Some(addons)
}

/// Appends accepted armor addon models whose slots remain free.
fn apply_armor_addons(
    world: &World,
    addon_forms: &[FormId],
    female: bool,
    equipment: &mut WornEquipment,
) {
    for addon_form in addon_forms {
        let Some(addon) = world.armor_addon_by_form(*addon_form) else {
            continue;
        };

        if addon.biped_slots != 0 && equipment.occupied_slots & addon.biped_slots != 0 {
            continue;
        }

        let before = equipment.parts.len();

        push_equipment_model(&mut equipment.parts, addon_model(addon, female));

        if equipment.parts.len() > before {
            equipment.occupied_slots |= addon.biped_slots;
        }
    }
}

/// Appends one held weapon model attached to the skeleton weapon bone.
fn push_weapon_part(item: &Item, skeleton: Option<&str>, parts: &mut Vec<RaceActorPart>) -> bool {
    let Some(model) = item
        .biped_model
        .as_deref()
        .filter(|model| is_renderable_actor_model(model))
    else {
        return false;
    };
    let Some(skeleton) = skeleton else {
        return false;
    };

    parts.push(RaceActorPart {
        kind: ActorPartKind::Weapon,
        model: model.to_string(),
        texture: None,
        biped_slot: None,
        bone_attachment: Some(BoneAttachment {
            model: skeleton.to_string(),
            bone: "Weapon".to_string(),
        }),
    });

    true
}

/// Returns one armor item's sex-appropriate biped model.
fn armor_model(item: &Item, female: bool) -> Option<&str> {
    if female {
        item.female_biped_model
            .as_deref()
            .or(item.biped_model.as_deref())
    } else {
        item.biped_model.as_deref()
    }
}

/// Returns one armor addon's sex-appropriate biped model.
fn addon_model(addon: &ArmorAddon, female: bool) -> Option<&str> {
    if female {
        addon
            .female_biped_model
            .as_deref()
            .or(addon.biped_model.as_deref())
    } else {
        addon.biped_model.as_deref()
    }
}

/// Appends one renderable equipment model unless an identical path is already worn.
fn push_equipment_model(parts: &mut Vec<RaceActorPart>, model: Option<&str>) {
    let Some(model) = model.filter(|model| is_renderable_actor_model(model)) else {
        return;
    };

    if parts
        .iter()
        .any(|part| part.model.eq_ignore_ascii_case(model))
    {
        return;
    }

    parts.push(RaceActorPart {
        kind: ActorPartKind::Equipment,
        model: model.to_string(),
        texture: None,
        biped_slot: None,
        bone_attachment: None,
    });
}
