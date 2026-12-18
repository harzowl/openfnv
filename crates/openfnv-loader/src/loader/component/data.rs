//! Global, game-setting, item and image-space component handlers.

use openfnv_data::{
    ActorBase, ArmorAddon, FormList, GameSetting, Global, ImageSpace, ImageSpaceModifier, Item,
    ItemKind, LeveledItem,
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

/// Decodes `NPC_` or `CREA` actor data and stores it.
pub(super) fn load_actor_base(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = ActorBase::decode(
        subrecords
            .iter()
            .map(|entry| (entry.signature(), entry.data())),
    )?;
    data.script = context.resolve_link(data.script)?;
    context.world.set_actor_base(context.form, data)?;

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
