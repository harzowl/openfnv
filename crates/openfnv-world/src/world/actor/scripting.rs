//! Script and quest components stored on the runtime world.

use openfnv_core::FormId;
use openfnv_data::{Quest, RecordKind, Script};

use crate::error::Result;
use crate::form::{FormHandle, FormLink};
use crate::world::World;

impl World {
    /// Requires an `SCPT` form.
    pub fn set_script(&mut self, form: FormHandle, value: Script) -> Result<()> {
        self.require_kind(form, RecordKind::Script)?;
        self.quest_store.scripts.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no script component.
    #[must_use]
    pub fn script_data(&self, form: FormHandle) -> Option<&Script> {
        self.quest_store.scripts.get(&form)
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

        self.actor_base_by_form(form)
            .and_then(|actor| actor.attachments.script)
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

        if self.quest_store.quests.insert(form, value).is_none() {
            self.quest_store.quest_order.push(form);
        }

        Ok(())
    }

    /// `None` when the form has no quest component.
    #[must_use]
    pub fn quest_data(&self, form: FormHandle) -> Option<&Quest> {
        self.quest_store.quests.get(&form)
    }

    /// Iterates quest components in form insertion order.
    pub fn quests(&self) -> impl Iterator<Item = QuestRecord<'_>> {
        self.quest_store.quest_order.iter().filter_map(|handle| {
            self.quest_data(*handle).map(|quest| QuestRecord {
                link: FormLink::new(*handle),
                quest,
            })
        })
    }

    /// Iterates start-game-enabled quests that resolve to a loaded script.
    pub fn start_game_scripts(&self) -> impl Iterator<Item = StartGameScript<'_>> {
        self.quest_store.quest_order.iter().filter_map(|handle| {
            let quest = self.quest_data(*handle)?;

            if !quest.is_start_game_enabled() {
                return None;
            }

            let script_id = quest.script?;
            let script_form = self.form(script_id)?;
            let script = self.script_data(script_form)?;

            Some(StartGameScript {
                link: FormLink::new(*handle),
                quest,
                script_id,
                script,
            })
        })
    }
}

/// One quest handle paired with its loaded quest data.
#[derive(Clone, Copy)]
pub struct QuestRecord<'a> {
    /// Handle identifying the quest in the form arena.
    pub link: FormLink,

    /// Loaded quest data referenced by `handle`.
    pub quest: &'a Quest,
}
impl std::ops::Deref for QuestRecord<'_> {
    type Target = FormLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for QuestRecord<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

/// One start-game quest resolved to its attached script component.
#[derive(Clone, Copy)]
pub struct StartGameScript<'a> {
    /// Handle identifying the quest in the form arena.
    pub link: FormLink,

    /// Loaded quest data whose start-game flag is enabled.
    pub quest: &'a Quest,

    /// Resolved FormID of the quest's attached script.
    pub script_id: FormId,

    /// Loaded script component resolved from `script_id`.
    pub script: &'a Script,
}
impl std::ops::Deref for StartGameScript<'_> {
    type Target = FormLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for StartGameScript<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}
