//! Reference and inventory-item script locals exposed to `ShowVars`.

use openfnv_core::FormId;
use openfnv_world::World;

use super::ScriptRuntime;
use crate::host::{PLAYER_REFERENCE, ensure_inventory};
use crate::variables::{ScriptLocalsView, ShowVarsSnapshot};

impl ScriptRuntime {
    /// Returns the script locals visible from `ShowVars` for one reference.
    pub fn show_vars(&mut self, world: &World, owner: FormId) -> ShowVarsSnapshot {
        if owner == PLAYER_REFERENCE
            || world
                .form(owner)
                .and_then(|handle| world.reference_by_form(handle))
                .is_some()
        {
            ensure_inventory(world, &mut self.shared, owner, 1);
        }

        let reference = self.reference_locals_view(world, owner);
        let items = self.item_locals_views(world, owner);

        ShowVarsSnapshot { reference, items }
    }

    /// Builds and caches the reference's attached-script local view.
    fn reference_locals_view(&mut self, world: &World, owner: FormId) -> Option<ScriptLocalsView> {
        let script_form = world.reference_script(owner)?;
        let script = world.script_by_form(script_form)?;
        let locals = self
            .shared
            .global_vars
            .reference_locals
            .entry(owner)
            .or_insert_with(|| crate::vm::locals::Locals::from_script(script));

        Some(ScriptLocalsView::from_script(script, locals))
    }

    /// Overrides one cached reference local value for tests.
    #[cfg(test)]
    pub(crate) fn set_reference_local(&mut self, form: FormId, id: u32, value: f64) {
        if let Some(locals) = self.shared.global_vars.reference_locals.get_mut(&form) {
            locals.set(id, value);
        }
    }

    /// Builds views for each scripted inventory stack in stack order.
    fn item_locals_views(&mut self, world: &World, owner: FormId) -> Vec<ScriptLocalsView> {
        let Some(inventory) = self.shared.inventory_state.inventories.get_mut(&owner) else {
            return Vec::new();
        };

        let stacks = inventory.stacks_mut();

        for stack in stacks.iter_mut() {
            stack.ensure_script_locals(world);
        }

        stacks
            .iter()
            .filter(|stack| stack.count > 0)
            .filter_map(|stack| {
                let locals = stack.script_locals()?;
                let script_form = world.script_attachment(stack.item)?;
                let script = world.script_by_form(script_form)?;

                Some(ScriptLocalsView::from_script(script, locals))
            })
            .collect()
    }
}
