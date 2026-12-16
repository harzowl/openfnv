//! Script and quest components stored on the runtime world.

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

    /// Requires a `QUST` form.
    pub fn set_quest(&mut self, form: FormHandle, value: Quest) -> Result<()> {
        self.require_kind(form, RecordKind::Quest)?;
        self.quests.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no quest component.
    #[must_use]
    pub fn quest_data(&self, form: FormHandle) -> Option<&Quest> {
        self.quests.get(&form)
    }

    /// Iterates quest components in form insertion order.
    pub fn quests(&self) -> impl Iterator<Item = (FormHandle, &Quest)> {
        self.forms.iter().filter_map(|(handle, form)| {
            (form.kind() == RecordKind::Quest)
                .then(|| self.quest_data(handle).map(|q| (handle, q)))
                .flatten()
        })
    }
}
