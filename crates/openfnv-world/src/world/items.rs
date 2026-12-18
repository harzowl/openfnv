//! Inventory, form-list, leveled-list and actor-base components on the world.

use std::collections::HashMap;

use openfnv_core::FormId;
use openfnv_data::{ActorBase, ArmorAddon, FormList, Item, LeveledItem, RecordKind};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

/// Inventory-related components keyed by form.
#[derive(Default)]
pub(crate) struct InventoryComponents {
    /// Inventory item and container definitions, keyed by form.
    pub(crate) items: HashMap<FormHandle, Item>,

    /// FormID lists, keyed by form.
    pub(crate) form_lists: HashMap<FormHandle, FormList>,

    /// Leveled item lists, keyed by form.
    pub(crate) leveled_items: HashMap<FormHandle, LeveledItem>,

    /// Armor addon display records, keyed by form.
    pub(crate) armor_addons: HashMap<FormHandle, ArmorAddon>,

    /// Actor base records, keyed by form.
    pub(crate) actor_bases: HashMap<FormHandle, ActorBase>,
}

impl World {
    /// Requires an inventory item or container form.
    pub fn set_item(&mut self, form: FormHandle, value: Item) -> Result<()> {
        self.require_kind(form, RecordKind::Item)?;
        self.inventory.items.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no item or container component.
    #[must_use]
    pub fn item_data(&self, form: FormHandle) -> Option<&Item> {
        self.inventory.items.get(&form)
    }

    /// Returns an item component by resolved FormID.
    #[must_use]
    pub fn item_by_form(&self, form: FormId) -> Option<&Item> {
        self.form(form).and_then(|handle| self.item_data(handle))
    }

    /// Stores a form-list component.
    pub fn set_form_list(&mut self, form: FormHandle, value: FormList) -> Result<()> {
        self.require_kind(form, RecordKind::FormList)?;
        self.inventory.form_lists.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no form-list component.
    #[must_use]
    pub fn form_list_data(&self, form: FormHandle) -> Option<&FormList> {
        self.inventory.form_lists.get(&form)
    }

    /// Returns a form-list component by resolved FormID.
    #[must_use]
    pub fn form_list_by_form(&self, form: FormId) -> Option<&FormList> {
        self.form(form)
            .and_then(|handle| self.form_list_data(handle))
    }

    /// Stores a leveled item list component.
    pub fn set_leveled_item(&mut self, form: FormHandle, value: LeveledItem) -> Result<()> {
        self.require_kind(form, RecordKind::LeveledItem)?;
        self.inventory.leveled_items.insert(form, value);

        Ok(())
    }

    /// Returns a leveled item list by resolved FormID.
    #[must_use]
    pub fn leveled_item_by_form(&self, form: FormId) -> Option<&LeveledItem> {
        let handle = self.form(form)?;

        self.inventory.leveled_items.get(&handle)
    }

    /// Stores an armor addon display record.
    pub fn set_armor_addon(&mut self, form: FormHandle, value: ArmorAddon) -> Result<()> {
        self.require_kind(form, RecordKind::ArmorAddon)?;
        self.inventory.armor_addons.insert(form, value);

        Ok(())
    }

    /// Returns an armor addon record by resolved FormID.
    #[must_use]
    pub fn armor_addon_by_form(&self, form: FormId) -> Option<&ArmorAddon> {
        let handle = self.form(form)?;

        self.inventory.armor_addons.get(&handle)
    }

    /// Stores actor configuration decoded from an `NPC_` or `CREA` record.
    pub fn set_actor_base(&mut self, form: FormHandle, value: ActorBase) -> Result<()> {
        self.require_kind(form, RecordKind::ActorBase)?;
        self.inventory.actor_bases.insert(form, value);

        Ok(())
    }

    /// Returns an actor base record by resolved FormID.
    #[must_use]
    pub fn actor_base_by_form(&self, form: FormId) -> Option<&ActorBase> {
        let handle = self.form(form)?;

        self.inventory.actor_bases.get(&handle)
    }
}
