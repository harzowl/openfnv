//! Script and quest component handlers.

use crate::error::Result;
use crate::loader::component::ComponentLoad;
use crate::loader::components;

impl ComponentLoad<'_> {
    /// Decodes a script record and resolves its form references.
    pub(super) fn load_script(&mut self) -> Result<()> {
        let data = components::decode_script(self.plugin, self.load_order, self.info)?;
        self.world.set_script(self.form, data)?;

        Ok(())
    }

    /// Decodes a quest record and resolves its script link.
    pub(super) fn load_quest(&mut self) -> Result<()> {
        let data = components::decode_quest(self.plugin, self.load_order, self.info)?;
        self.world.set_quest(self.form, data)?;

        Ok(())
    }

    /// Decodes a dialogue topic and stores it on the world.
    pub(super) fn load_dialogue(&mut self) -> Result<()> {
        let data = components::decode_dialogue_topic(self.plugin, self.load_order, self.info)?;
        self.world.set_dialogue_topic(self.form, data)?;

        Ok(())
    }

    /// Decodes a dialogue response with its enclosing topic and stores it.
    pub(super) fn load_dialogue_info(&mut self) -> Result<()> {
        let topic = crate::loader::group::topic(self.plugin.groups(), self.info.group);
        let data =
            components::decode_dialogue_info(self.plugin, self.load_order, self.info, topic)?;
        self.world.set_dialogue_info(self.form, data)?;

        Ok(())
    }

    /// Decodes a message box and stores it on the world.
    pub(super) fn load_message(&mut self) -> Result<()> {
        let data = components::decode_message(self.plugin, self.load_order, self.info)?;
        self.world.set_message(self.form, data)?;

        Ok(())
    }
}
