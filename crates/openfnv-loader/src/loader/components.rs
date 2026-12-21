//! Typed decoders that need the plugin load order for form links.

use openfnv_core::FormId;
use openfnv_data::{
    ClimateWeather, DataError, Landscape, Quest, Reference, Script, ScriptReference,
};
use openfnv_formats_esm::{LoadOrder, Plugin, RecordInfo, Subrecord};

use crate::error::Result;
use crate::loader::resolve;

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
            .map(openfnv_data::RecordField::from_subrecord),
    )?;

    for reference in &mut script.references {
        if let ScriptReference::Form { form } = reference {
            *form = resolve(plugin, load_order, *form)?;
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
            .map(openfnv_data::RecordField::from_subrecord),
    )?;
    quest.script = quest
        .script
        .map(|id| resolve(plugin, load_order, id))
        .transpose()?;

    for stage in &mut quest.stages {
        if let Some(script) = stage.script.as_mut() {
            resolve_script_references(script, |id| resolve(plugin, load_order, id))?;
        }
    }

    for objective in &mut quest.objectives {
        objective.target = objective
            .target
            .map(|id| resolve(plugin, load_order, id))
            .transpose()?;
    }

    Ok(quest)
}

/// Resolves every direct form reference in one decoded script.
fn resolve_script_references(
    script: &mut Script,
    mut resolve: impl FnMut(FormId) -> Result<FormId>,
) -> Result<()> {
    for reference in &mut script.references {
        if let ScriptReference::Form { form } = reference {
            *form = resolve(*form)?;
        }
    }

    Ok(())
}

/// Resolves the texture FormIDs inside one landscape.
pub(crate) fn resolve_landscape(
    plugin: &Plugin,
    load_order: &LoadOrder,
    data: Landscape,
) -> Result<Landscape> {
    resolve_landscape_with(data, |id| resolve(plugin, load_order, id))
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
    let mut data = match Reference::builder()
        .flags(info.flags)
        .fields(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )
        .build()
    {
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
            .map(openfnv_data::RecordField::from_subrecord),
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
        entry.weather = resolve(plugin, load_order, entry.weather)?;
        entry.global = entry
            .global
            .map(|global| resolve(plugin, load_order, global))
            .transpose()?;
    }

    Ok(())
}

/// Decodes one `DIAL` topic and resolves its quest links.
pub(crate) fn decode_dialogue_topic(
    plugin: &Plugin,
    load_order: &LoadOrder,
    info: &RecordInfo,
) -> Result<openfnv_data::DialogueTopic> {
    let subrecords = plugin.subrecords(info)?;
    let mut topic = openfnv_data::DialogueTopic::decode(
        subrecords
            .iter()
            .map(openfnv_data::RecordField::from_subrecord),
    )?;

    for quest in &mut topic.quests {
        *quest = resolve(plugin, load_order, *quest)?;
    }

    Ok(topic)
}

/// Decodes one `INFO` response, its owning topic, conditions and result script.
pub(crate) fn decode_dialogue_info(
    plugin: &Plugin,
    load_order: &LoadOrder,
    info: &RecordInfo,
    topic: Option<FormId>,
) -> Result<openfnv_data::DialogueInfo> {
    let subrecords = plugin.subrecords(info)?;
    let topic = topic
        .map(|id| resolve(plugin, load_order, id))
        .transpose()?;
    let mut response = openfnv_data::DialogueInfo::builder()
        .topic(topic)
        .fields(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )
        .build()?;

    resolve_dialogue_links(&mut response, |id| resolve(plugin, load_order, id))?;

    for condition in &mut response.conditions {
        resolve_condition(condition, |id| resolve(plugin, load_order, id))?;
    }

    for script in &mut response.scripts {
        resolve_script_references(script, |id| resolve(plugin, load_order, id))?;
    }

    Ok(response)
}

/// Resolves topic links, animations and sound references in one response.
fn resolve_dialogue_links(
    response: &mut openfnv_data::DialogueInfo,
    mut resolve: impl FnMut(FormId) -> Result<FormId>,
) -> Result<()> {
    for quest in &mut response.quests {
        *quest = resolve(*quest)?;
    }

    for next in &mut response.next_topics {
        *next = resolve(*next)?;
    }

    for follow_up in &mut response.follow_up_infos {
        *follow_up = resolve(*follow_up)?;
    }

    if let Some(animation) = response.speaker_animation.as_mut() {
        *animation = resolve(*animation)?;
    }

    if let Some(animation) = response.listener_animation.as_mut() {
        *animation = resolve(*animation)?;
    }

    for line in &mut response.lines {
        if let Some(sound) = line.sound.as_mut() {
            *sound = resolve(*sound)?;
        }
    }

    Ok(())
}

/// Resolves form links inside one dialogue condition using its function shape.
fn resolve_condition(
    condition: &mut openfnv_data::DialogueCondition,
    mut resolve: impl FnMut(FormId) -> Result<FormId>,
) -> Result<()> {
    let first_is_form = matches!(
        condition.function,
        0x003a | 0x003b | 0x0048 | 0x004f | 0x01a4 | 0x01a5 | 0x0192 | 0x0191
    );

    if first_is_form && condition.first_arg != 0 {
        condition.first_arg = resolve(FormId::from_raw(condition.first_arg))?.raw();
    }

    if let Some(global) = condition.comparison_global.as_mut() {
        *global = resolve(*global)?;
    }

    if let Some(reference) = condition.reference.as_mut() {
        *reference = resolve(*reference)?;
    }

    Ok(())
}

/// Decodes one `MESG` message box.
pub(crate) fn decode_message(
    plugin: &Plugin,
    load_order: &LoadOrder,
    info: &RecordInfo,
) -> Result<openfnv_data::Message> {
    let subrecords = plugin.subrecords(info)?;
    let mut message = openfnv_data::Message::decode(
        subrecords
            .iter()
            .map(openfnv_data::RecordField::from_subrecord),
    )?;

    if let Some(icon) = message.icon.as_mut() {
        *icon = resolve(plugin, load_order, *icon)?;
    }

    Ok(message)
}
