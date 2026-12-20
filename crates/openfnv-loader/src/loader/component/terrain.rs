//! Static, cell and terrain component handlers.

use openfnv_data::{
    Cell, Furniture, LandTexture, Static, StaticCollection, TextureSet, Worldspace,
};

use crate::error::{LoadError, Result};
use crate::loader::Loader;
use crate::loader::component::ComponentLoad;
use crate::loader::{components, group};

/// Decodes and stores a static, door or activator model component.
pub(super) fn load_static(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Static::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    data.script = context.resolve_link(data.script)?;
    context.world.set_static(context.form, data)?;

    Ok(())
}

/// Decodes a furniture base record and resolves its script link.
pub(super) fn load_furniture(context: &mut ComponentLoad<'_>) -> Result<()> {
    let fields = context.subrecords()?;
    let mut furniture =
        Furniture::decode(fields.iter().map(|entry| (entry.signature(), entry.data())))?;
    furniture.script = context.resolve_link(furniture.script)?;
    context.world.set_furniture(context.form, furniture)?;

    Ok(())
}

/// Decodes a static collection and resolves every part's base form.
pub(super) fn load_static_collection(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = StaticCollection::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    for part in &mut data.parts {
        part.base = context.resolve(part.base)?;
    }

    context.world.set_static_collection(context.form, data)?;

    Ok(())
}

/// Decodes a worldspace and resolves its climate, image-space and parent links.
pub(super) fn load_worldspace(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Worldspace::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    data.climate = context.resolve_link(data.climate)?;
    data.image_space = context.resolve_link(data.image_space)?;
    data.parent = context.resolve_link(data.parent)?;
    context.world.set_worldspace(context.form, data)?;

    Ok(())
}

/// Decodes a cell and resolves regions, links and its enclosing worldspace.
pub(super) fn load_cell(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Cell::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    for region in &mut data.regions {
        *region = context.resolve(*region)?;
    }

    data.climate = context.resolve_link(data.climate)?;
    data.image_space = context.resolve_link(data.image_space)?;
    data.owner = context.resolve_link(data.owner)?;

    let worldspace = group::worldspace(context.plugin.groups(), context.info.group)
        .map(|label| context.resolve(label))
        .transpose()?
        .map(|worldspace| {
            context
                .world
                .form(worldspace)
                .ok_or(LoadError::MissingWorldspace {
                    cell: context.id,
                    worldspace,
                })
        })
        .transpose()?;
    context.world.upsert_cell(context.form, data, worldspace)?;

    Ok(())
}

/// Decodes and attaches a landscape, counting corrupt streams as skips.
pub(super) fn load_landscape(context: &mut ComponentLoad<'_>) -> Result<()> {
    let cell = Loader::cell_of(
        context.plugin,
        context.load_order,
        context.world,
        context.id,
        context.info.group,
    )?;
    let Ok(subrecords) = context.plugin.subrecords(context.info) else {
        context.stats.skipped_landscapes += 1;

        return Ok(());
    };
    let Some(data) = components::decode_landscape(&subrecords) else {
        context.stats.skipped_landscapes += 1;

        return Ok(());
    };
    let data = components::resolve_landscape(context.plugin, context.load_order, data)?;
    context.world.set_landscape(cell, data)?;
    context.stats.landscapes += 1;

    Ok(())
}

/// Decodes a land texture and resolves its texture-set link.
pub(super) fn load_land_texture(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = LandTexture::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    data.texture_set = context.resolve_link(data.texture_set)?;
    context.world.set_land_texture(context.form, data)?;

    Ok(())
}

/// Reads diffuse and normal texture paths and attaches them to the form.
pub(super) fn load_texture_set(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let data = TextureSet::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    context.world.set_texture_set(context.form, data)?;

    Ok(())
}
