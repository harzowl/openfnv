//! Deterministic cell and reference indexes maintained by world mutations.

use openfnv_core::FormId;

use crate::form::{Form, FormHandle};
use crate::world::World;

impl World {
    /// `None` when no form uses the ID.
    #[must_use]
    pub fn form(&self, id: FormId) -> Option<FormHandle> {
        self.forms.handle(id)
    }

    /// `None` for a stale handle.
    #[must_use]
    pub fn form_data(&self, form: FormHandle) -> Option<&Form> {
        self.forms.get(form)
    }

    /// Iterates form headers in insertion order.
    pub fn forms(&self) -> impl Iterator<Item = (FormHandle, &Form)> {
        self.forms.iter()
    }
}
