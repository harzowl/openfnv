//! Script and quest components stored on the runtime world.

use openfnv_core::FormId;
use openfnv_data::{Quest, RecordKind, Script};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Requires an `SCPT` form.
    pub fn set_script(&mut self, form: FormHandle, value: Script) -> Result<()> {
        self.require_kind(form, RecordKind::Script)?;
        self.scripts.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no script component.
    #[must_use]
    pub fn script_data(&self, form: FormHandle) -> Option<&Script> {
        self.scripts.get(&form)
    }

    /// Returns a script component by resolved FormID.
    #[must_use]
    pub fn script_by_form(&self, form: FormId) -> Option<&Script> {
        self.form(form).and_then(|handle| self.script_data(handle))
    }

    /// Returns the script form attached to a scriptable base form.
    #[must_use]
    pub fn script_attachment(&self, form: FormId) -> Option<FormId> {
        let handle = self.form(form)?;

        if let Some(item) = self.item_data(handle) {
            return item.script;
        }

        if let Some(static_data) = self.static_data(handle) {
            return static_data.script;
        }

        self.actor_base_by_form(form).and_then(|actor| actor.script)
    }

    /// Returns the script attached to a placed reference through its base form.
    #[must_use]
    pub fn reference_script(&self, form: FormId) -> Option<FormId> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;
        let base = self.reference(reference)?.data().base;

        self.script_attachment(base)
    }

    /// Requires a `QUST` form.
    pub fn set_quest(&mut self, form: FormHandle, value: Quest) -> Result<()> {
        self.require_kind(form, RecordKind::Quest)?;

        if self.quests.insert(form, value).is_none() {
            self.quest_order.push(form);
        }

        Ok(())
    }

    /// `None` when the form has no quest component.
    #[must_use]
    pub fn quest_data(&self, form: FormHandle) -> Option<&Quest> {
        self.quests.get(&form)
    }

    /// Iterates quest components in form insertion order.
    pub fn quests(&self) -> impl Iterator<Item = (FormHandle, &Quest)> {
        self.quest_order
            .iter()
            .filter_map(|handle| self.quest_data(*handle).map(|quest| (*handle, quest)))
    }

    /// Iterates start-game-enabled quests that resolve to a loaded script.
    pub fn start_game_scripts(
        &self,
    ) -> impl Iterator<Item = (FormHandle, &Quest, FormId, &Script)> {
        self.quest_order.iter().filter_map(|handle| {
            let quest = self.quest_data(*handle)?;

            if !quest.is_start_game_enabled() {
                return None;
            }

            let script_id = quest.script?;
            let script_form = self.form(script_id)?;
            let script = self.script_data(script_form)?;

            Some((*handle, quest, script_id, script))
        })
    }
}
