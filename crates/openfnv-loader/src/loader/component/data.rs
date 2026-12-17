//! Global, game-setting and image-space component handlers.

use openfnv_data::{GameSetting, Global, ImageSpace, ImageSpaceModifier};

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
