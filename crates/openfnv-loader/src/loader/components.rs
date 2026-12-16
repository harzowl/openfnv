//! Typed decoders that need the plugin load order for form links.

use openfnv_data::{ClimateWeather, Landscape, Quest, Script, ScriptReference};
use openfnv_formats_esm::{LoadOrder, Plugin, RecordInfo};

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
    mut data: Landscape,
) -> Result<Landscape> {
    for layer in &mut data.base_layers {
        layer.texture = Loader::resolve(plugin, load_order, layer.texture)?;
    }

    for layer in &mut data.alpha_layers {
        layer.texture = Loader::resolve(plugin, load_order, layer.texture)?;
    }

    Ok(data)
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
