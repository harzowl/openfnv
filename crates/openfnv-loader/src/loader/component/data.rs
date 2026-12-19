//! Global, game-setting, item and image-space component handlers.

use openfnv_data::{
    ActorBase, ArmorAddon, Class, Eyes, Faction, FormList, GameSetting, Global, Hair, Idle,
    ImageSpace, ImageSpaceModifier, Item, ItemKind, LeveledItem, Package, Perk, Race, VoiceType,
};

use crate::error::Result;
use crate::loader::component::ComponentLoad;

/// Decodes and stores a global scalar.
pub(super) fn load_global(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = Global::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_global(context.form, data)?;

    Ok(())
}

/// Decodes one inventory item or container and resolves its contained item links.
pub(super) fn load_item(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let Some(kind) = ItemKind::from_signature(context.info.signature) else {
        return Ok(());
    };
    let mut data = Item::decode(
        kind,
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    for entry in &mut data.contained_items {
        entry.item = context.resolve(entry.item)?;

        if let Some(owner) = entry.owner {
            entry.owner = Some(context.resolve(owner)?);
        }
    }

    data.biped_model_list = context.resolve_link(data.biped_model_list)?;
    data.script = context.resolve_link(data.script)?;
    context.world.set_item(context.form, data)?;

    Ok(())
}

/// Decodes a form list and resolves its entry links.
pub(super) fn load_form_list(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = FormList::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    for form in &mut data.forms {
        *form = context.resolve(*form)?;
    }

    context.world.set_form_list(context.form, data)?;

    Ok(())
}

/// Decodes a leveled item list and resolves its entry and global links.
pub(super) fn load_leveled_item(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = LeveledItem::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    data.chance_global = context.resolve_link(data.chance_global)?;

    for candidate in &mut data.entries {
        candidate.item = context.resolve(candidate.item)?;

        if let Some(owner_form) = candidate.owner {
            candidate.owner = Some(context.resolve(owner_form)?);
        }
    }

    context.world.set_leveled_item(context.form, data)?;

    Ok(())
}

/// Decodes an armor addon display record.
pub(super) fn load_armor_addon(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = ArmorAddon::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_armor_addon(context.form, data)?;

    Ok(())
}

/// Decodes `NPC_` or `CREA` actor data, resolves links and stores it.
pub(super) fn load_actor_base(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = ActorBase::decode_for_signature(
        context.info.signature,
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    data.script = context.resolve_link(data.script)?;
    data.race = context.resolve_link(data.race)?;
    data.class = context.resolve_link(data.class)?;
    data.voice_type = context.resolve_link(data.voice_type)?;
    data.death_item = context.resolve_link(data.death_item)?;
    data.template = context.resolve_link(data.template)?;
    data.hair = context.resolve_link(data.hair)?;
    data.eyes = context.resolve_link(data.eyes)?;

    for package in &mut data.packages {
        *package = context.resolve(*package)?;
    }

    for membership in &mut data.factions {
        membership.faction = context.resolve(membership.faction)?;
    }

    for entry in &mut data.items {
        entry.item = context.resolve(entry.item)?;
    }

    context.world.set_actor_base(context.form, data)?;

    Ok(())
}

/// Decodes a `FACT` record and resolves its relation factions.
pub(super) fn load_faction(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Faction::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;

    for relation in &mut data.relations {
        relation.faction = context.resolve(relation.faction)?;
    }

    context.world.set_faction(context.form, data)?;

    Ok(())
}

/// Decodes a `RACE` record and resolves its default voice links.
pub(super) fn load_race(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Race::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    data.male_voice = context.resolve_link(data.male_voice)?;
    data.female_voice = context.resolve_link(data.female_voice)?;

    for hair in &mut data.hair_styles {
        *hair = context.resolve(*hair)?;
    }

    for eyes in &mut data.eye_colors {
        *eyes = context.resolve(*eyes)?;
    }

    context.world.set_race(context.form, data)?;

    Ok(())
}

/// Decodes a `HAIR` record and stores its model and names.
pub(super) fn load_hair(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = Hair::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    context.world.set_hair(context.form, data)?;

    Ok(())
}

/// Decodes an `EYES` record and stores its texture and names.
pub(super) fn load_eyes(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = Eyes::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    context.world.set_eyes(context.form, data)?;

    Ok(())
}

/// Decodes a `CLAS` record and stores its skills, flags and attributes.
pub(super) fn load_class(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = Class::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    context.world.set_class(context.form, data)?;

    Ok(())
}

/// Decodes a `PERK` record and stores its rank and availability metadata.
pub(super) fn load_perk(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = Perk::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    context.world.set_perk(context.form, data)?;

    Ok(())
}

/// Decodes a `VTYP` record and stores its dialogue flags.
pub(super) fn load_voice_type(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = VoiceType::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    context.world.set_voice_type(context.form, data)?;

    Ok(())
}

/// Reads engine or gameplay setting subrecords and attaches them to the form.
pub(super) fn load_game_setting(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = GameSetting::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_game_setting(context.form, data)?;

    Ok(())
}

/// Reads image-space modifier tracks and stores the form for weather lookups.
pub(super) fn load_image_space_modifier(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = ImageSpaceModifier::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_image_space_modifier(context.form, data)?;

    Ok(())
}

/// Decodes and stores a base image-space block.
pub(super) fn load_image_space(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = ImageSpace::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_image_space(context.form, data)?;

    Ok(())
}

/// Decodes an `IDLE` record and resolves its parent idle link.
pub(super) fn load_idle(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Idle::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    data.parent = context.resolve_link(data.parent)?;
    data.previous_sibling = context.resolve_link(data.previous_sibling)?;
    context.world.set_idle(context.form, data)?;

    Ok(())
}

/// Decodes a `PACK` record and resolves its location, condition and idle links.
pub(super) fn load_package(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Package::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    if let Some(reference) = data.location.reference() {
        data.location.value = context.resolve(reference)?.raw();
    }

    for condition in &mut data.conditions {
        crate::loader::components::resolve_condition(condition, |id| context.resolve(id))?;
    }

    for idle in &mut data.idles {
        *idle = context.resolve(*idle)?;
    }

    context.world.set_package(context.form, data)?;

    Ok(())
}
