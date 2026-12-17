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
