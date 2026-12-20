//! Worn armor, glove addon and held weapon model selection.

use openfnv_core::FormId;
use openfnv_data::{ArmorAddon, Item, ItemKind};
use openfnv_world::World;

use crate::placement::{ActorPartKind, BoneAttachment, RaceActorPart, is_renderable_actor_model};

/// Returns renderable worn equipment for an actor base's default inventory.
#[must_use]
pub fn actor_equipment_parts(world: &World, actor: FormId, female: bool) -> Vec<RaceActorPart> {
    let Some(base) = world.actor_base_by_form(actor) else {
        return Vec::new();
    };
    let items: Vec<FormId> = base
        .items
        .iter()
        .filter(|entry| entry.count > 0)
        .map(|entry| entry.item)
        .collect();

    equipment_parts_for_items(world, &items, female, base.model.as_deref())
}

/// Selects non-conflicting worn armor, its addon models and the first held weapon.
#[must_use]
pub fn equipment_parts_for_items(
    world: &World,
    items: &[FormId],
    female: bool,
    skeleton: Option<&str>,
) -> Vec<RaceActorPart> {
    let mut parts = Vec::new();
    let mut occupied_slots = 0u32;
    let mut weapon_selected = false;

    for item_form in items {
        let Some(item) = world.item_by_form(*item_form) else {
            continue;
        };

        match item.kind {
            ItemKind::Armor => {
                apply_armor_item(world, item, female, &mut parts, &mut occupied_slots);
            }
            ItemKind::Weapon if !weapon_selected => {
                weapon_selected = push_weapon_part(item, skeleton, &mut parts);
            }
            _ => {}
        }
    }

    parts
}

/// Appends one armor item and its addon models when its slots are free.
fn apply_armor_item(
    world: &World,
    item: &Item,
    female: bool,
    parts: &mut Vec<RaceActorPart>,
    occupied_slots: &mut u32,
) {
    if item.biped_slots != 0 && *occupied_slots & item.biped_slots != 0 {
        return;
    }

    let before = parts.len();

    push_equipment_model(parts, armor_model(item, female));

    if let Some(list_form) = item.biped_model_list
        && let Some(list) = world.form_list_by_form(list_form)
    {
        for addon_form in &list.forms {
            if let Some(addon) = world.armor_addon_by_form(*addon_form) {
                push_equipment_model(parts, addon_model(addon, female));
            }
        }
    }

    if parts.len() > before {
        *occupied_slots |= item.biped_slots;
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
        bone_attachment: None,
    });
}
