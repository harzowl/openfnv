//! Reference scripts, dialogue conditions and opening-state runtime accessors.

use openfnv_core::FormId;
use openfnv_data::{DialogueCondition, Script};
use openfnv_world::World;

use super::condition::{compare_condition, condition_value};
use super::{HostAdapter, Locals, ScriptRuntime, ScriptView, script_of};
use crate::ScriptCoreHost;
use crate::state::SharedState;
use crate::vm;

/// One scripted reference in the current cell paired with its attached script.
#[derive(Clone)]
pub(super) struct ReferenceScript {
    /// Placed reference form whose GameMode block runs each frame.
    pub(super) reference: FormId,

    /// Attached script form whose GameMode block executes for the reference.
    pub(super) script: FormId,
}

impl ScriptRuntime {
    /// Runs GameMode blocks of scripted references in the current cell.
    pub(super) fn update_reference_scripts(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        elapsed: f32,
    ) {
        let cell = view.player_cell;

        if self.reference_cell != cell || self.reference_scripts.is_empty() {
            self.reference_cell = cell;
            self.reference_scripts.clear();

            if let Some(cell_id) = cell
                && let Some(handle) = world.cell_by_id(cell_id)
            {
                for reference in world.cell_reference_forms(handle) {
                    let Some(script_id) = world.reference_script(reference) else {
                        continue;
                    };

                    if world.script_by_form(script_id).is_some() {
                        self.reference_scripts.push(ReferenceScript {
                            reference,
                            script: script_id,
                        });
                    }
                }
            }
        }

        let scripts = self.reference_scripts.clone();

        for entry in scripts {
            let reference = entry.reference;
            let script_id = entry.script;

            if self.failed_reference_scripts.contains(&reference) {
                continue;
            }

            let Some(script) = script_of(world, script_id).cloned() else {
                continue;
            };
            let mut locals = self.shared.take_reference_locals(reference, &script);
            let mut host = runtime_host(
                world,
                view,
                &mut self.shared,
                f64::from(elapsed),
                self.settings.processor_count,
            );

            match vm::run_event_block_owned(
                &script,
                &mut locals,
                &mut host,
                0,
                None,
                Some(reference),
            ) {
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(
                        reference = reference.raw(),
                        script = script_id.raw(),
                        ?error,
                        "reference script stopped"
                    );
                    self.failed_reference_scripts.insert(reference);
                }
            }

            if locals.take_dirty() {
                self.shared
                    .publish_quest_locals(reference, reference, &locals);
            }

            self.shared
                .global_vars
                .reference_locals
                .insert(reference, locals);
        }
    }

    /// Evaluates one dialogue condition against the current runtime state.
    pub fn condition_passes(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        condition: &DialogueCondition,
        speaker: Option<FormId>,
        listener: Option<FormId>,
    ) -> bool {
        let host = HostAdapter::with_default_timing(
            world,
            view,
            &mut self.shared,
            self.settings.processor_count,
        );
        let subject = match condition.run_on {
            1 => listener,
            2 | 3 => condition.reference,
            0 => speaker,
            _ => speaker,
        };
        let Some(value) = condition_value(&host, condition, subject) else {
            return false;
        };
        let reference = if let Some(global) = condition.comparison_global {
            host.global_value(global).ok()
        } else {
            Some(f64::from(condition.comparison))
        };
        let Some(reference) = reference else {
            return false;
        };

        compare_condition(condition.comparison_code(), value, reference)
    }

    /// Runs one attached reference event block and returns whether it existed.
    pub fn run_reference_event_with_action(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        reference: FormId,
        block_id: i16,
        action: Option<FormId>,
    ) -> bool {
        self.shared.presentation.action_ref = action;

        let result = self.run_reference_event(world, view, reference, block_id);
        self.shared.presentation.action_ref = None;

        result
    }

    /// Returns the script override transform for a reference, when present.
    #[must_use]
    pub fn reference_transform_override(&self, form: FormId) -> Option<openfnv_data::Transform> {
        self.shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.transform)
    }

    /// Returns the furniture reference currently used by an actor.
    #[must_use]
    pub fn current_furniture_ref(&self, actor: FormId) -> Option<FormId> {
        self.shared.reference_state.furniture.get(&actor).copied()
    }

    /// Queues one message-box button result for `GetButtonPressed`.
    pub fn set_button_pressed(&mut self, button: i32) {
        self.shared.presentation.ui_flags.button_pressed = button;
    }

    /// Sets whether an actor is in dialogue.
    pub fn set_talking(&mut self, talking: bool) {
        self.shared.presentation.ui_flags.talking = talking;
    }

    /// Records the furniture reference currently used by an actor.
    pub fn set_furniture_ref(&mut self, actor: FormId, furniture: Option<FormId>) {
        if let Some(furniture) = furniture {
            self.shared
                .reference_state
                .furniture
                .insert(actor, furniture);
        } else {
            self.shared.reference_state.furniture.remove(&actor);
        }
    }

    /// Returns one quest-local variable value by compiler variable ID.
    #[must_use]
    pub fn quest_variable(&self, quest: FormId, id: u16) -> f64 {
        self.shared
            .global_vars
            .quest_locals
            .get(&quest)
            .map_or(0.0, |locals| locals.get(u32::from(id)))
    }
}

/// Builds a script host adapter borrowing the world, view and shared state.
pub(super) fn runtime_host<'a>(
    world: &'a mut World,
    view: &'a ScriptView,
    shared: &'a mut SharedState,
    seconds_passed: f64,
    processor_count: u32,
) -> HostAdapter<'a> {
    HostAdapter::timed(world, view, shared, seconds_passed, processor_count)
}

impl SharedState {
    /// Removes reference script locals for one run, creating fresh locals if absent.
    pub(crate) fn take_reference_locals(&mut self, reference: FormId, script: &Script) -> Locals {
        self.global_vars
            .reference_locals
            .remove(&reference)
            .unwrap_or_else(|| Locals::from_script(script))
    }
}
