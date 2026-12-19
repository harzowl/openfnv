//! Typed decoders that need the plugin load order for form links.

use openfnv_core::FormId;
use openfnv_data::{
    ClimateWeather, DataError, Landscape, Quest, Reference, Script, ScriptReference,
};
use openfnv_formats_esm::{LoadOrder, Plugin, RecordInfo, Subrecord};

use crate::error::Result;
use crate::loader::Loader;

/// Decodes one `SCPT` record and resolves its form references.
pub(crate) fn decode_script(
    plugin: &Plugin,
    load_order: &LoadOrder,
    info: &RecordInfo,
) -> Result<Script> {
    let subrecords = plugin.subrecords(info)?;
    let mut script = Script::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;

    for reference in &mut script.references {
        if let ScriptReference::Form { form } = reference {
            *form = Loader::resolve(plugin, load_order, *form)?;
        }
    }

    Ok(script)
}

/// Decodes one `QUST` record and resolves its script link.
pub(crate) fn decode_quest(
    plugin: &Plugin,
    load_order: &LoadOrder,
    info: &RecordInfo,
) -> Result<Quest> {
    let subrecords = plugin.subrecords(info)?;
    let mut quest = Quest::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )?;
    quest.script = quest
        .script
        .map(|id| Loader::resolve(plugin, load_order, id))
        .transpose()?;

    Ok(quest)
}

/// Resolves the texture FormIDs inside one landscape.
pub(crate) fn resolve_landscape(
    plugin: &Plugin,
    load_order: &LoadOrder,
    data: Landscape,
) -> Result<Landscape> {
    resolve_landscape_with(data, |id| Loader::resolve(plugin, load_order, id))
}

/// Resolves landscape texture links through a caller-supplied FormID resolver.
pub(crate) fn resolve_landscape_with(
    mut data: Landscape,
    mut resolve: impl FnMut(FormId) -> Result<FormId>,
) -> Result<Landscape> {
    for layer in &mut data.base_layers {
        layer.texture = resolve(layer.texture)?;
    }

    for layer in &mut data.alpha_layers {
        layer.texture = resolve(layer.texture)?;
    }

    Ok(data)
}

/// Decodes one reference and resolves its base, enable parent and door links.
///
/// Returns `None` when the record lacks a usable base or transform so callers
/// can count the retail warning-and-skip path.
pub(crate) fn decode_reference(
    info: &RecordInfo,
    subrecords: &[Subrecord],
    mut resolve: impl FnMut(FormId) -> Result<FormId>,
) -> Result<Option<Reference>> {
    let mut data = match Reference::decode(
        info.flags,
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    ) {
        Ok(data) => data,
        Err(DataError::MissingBase | DataError::MissingTransform) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    data.base = resolve(data.base)?;

    if let Some(parent) = &mut data.enable_parent {
        parent.parent = resolve(parent.parent)?;
    }

    if let Some(teleport) = &mut data.teleport {
        teleport.door = resolve(teleport.door)?;
    }

    data.linked_ref = data.linked_ref.map(&mut resolve).transpose()?;
    data.owner = data.owner.map(&mut resolve).transpose()?;

    Ok(Some(data))
}

/// Decodes one landscape payload, returning `None` for a corrupt stream.
pub(crate) fn decode_landscape(subrecords: &[Subrecord]) -> Option<Landscape> {
    Landscape::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )
    .ok()
}

/// Maps weather forms and chance globals in a climate or region list.
pub(crate) fn resolve_weathers(
    plugin: &Plugin,
    load_order: &LoadOrder,
    entries: &mut [ClimateWeather],
) -> Result<()> {
    for entry in entries {
        entry.weather = Loader::resolve(plugin, load_order, entry.weather)?;
        entry.global = entry
            .global
            .map(|global| Loader::resolve(plugin, load_order, global))
            .transpose()?;
    }

    Ok(())
}
