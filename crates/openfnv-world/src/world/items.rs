//! Inventory item, equipment and container components stored on the world.

use openfnv_data::{FormList, Item, RecordKind};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Requires an inventory item or container form.
    pub fn set_item(&mut self, form: FormHandle, value: Item) -> Result<()> {
        self.require_kind(form, RecordKind::Item)?;
        self.items.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no item or container component.
    #[must_use]
    pub fn item_data(&self, form: FormHandle) -> Option<&Item> {
        self.items.get(&form)
    }

    /// Returns an item component by resolved FormID.
    #[must_use]
    pub fn item_by_form(&self, form: openfnv_core::FormId) -> Option<&Item> {
        let handle = self.form(form)?;

        self.item_data(handle)
    }

    /// Stores a form-list component.
    pub fn set_form_list(&mut self, form: FormHandle, value: FormList) -> Result<()> {
        self.require_kind(form, RecordKind::FormList)?;
        self.form_lists.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no form-list component.
    #[must_use]
    pub fn form_list_data(&self, form: FormHandle) -> Option<&FormList> {
        self.form_lists.get(&form)
    }

    /// Returns a form-list component by resolved FormID.
    #[must_use]
    pub fn form_list_by_form(&self, form: openfnv_core::FormId) -> Option<&FormList> {
        let handle = self.form(form)?;

        self.form_list_data(handle)
    }
}
