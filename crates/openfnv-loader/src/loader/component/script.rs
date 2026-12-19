//! Script and quest component handlers.

use crate::error::Result;
use crate::loader::component::ComponentLoad;
use crate::loader::components;

/// Decodes a script record and resolves its form references.
pub(super) fn load_script(context: &mut ComponentLoad<'_>) -> Result<()> {
    let data = components::decode_script(context.plugin, context.load_order, context.info)?;
    context.world.set_script(context.form, data)?;

    Ok(())
}

/// Decodes a quest record and resolves its script link.
pub(super) fn load_quest(context: &mut ComponentLoad<'_>) -> Result<()> {
    let data = components::decode_quest(context.plugin, context.load_order, context.info)?;
    context.world.set_quest(context.form, data)?;

    Ok(())
}

/// Decodes a dialogue topic and stores it on the world.
pub(super) fn load_dialogue(context: &mut ComponentLoad<'_>) -> Result<()> {
    let data = components::decode_dialogue_topic(context.plugin, context.load_order, context.info)?;
    context.world.set_dialogue_topic(context.form, data)?;

    Ok(())
}

/// Decodes a dialogue response with its enclosing topic and stores it.
pub(super) fn load_dialogue_info(context: &mut ComponentLoad<'_>) -> Result<()> {
    let topic = crate::loader::group::topic(context.plugin.groups(), context.info.group);
    let data =
        components::decode_dialogue_info(context.plugin, context.load_order, context.info, topic)?;
    context.world.set_dialogue_info(context.form, data)?;

    Ok(())
}

/// Decodes a message box and stores it on the world.
pub(super) fn load_message(context: &mut ComponentLoad<'_>) -> Result<()> {
    let data = components::decode_message(context.plugin, context.load_order, context.info)?;
    context.world.set_message(context.form, data)?;

    Ok(())
}
