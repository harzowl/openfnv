//! Snapshot and restore of script runtime state for save documents.

mod types;

pub use types::{
    FurnitureSnapshot, GlobalSnapshot, LocalSnapshot, LocalsSnapshot, ObjectiveSnapshot,
    QuestSnapshot, ReferenceLockSnapshot, ReferenceSnapshot, ScriptSnapshot,
};

use std::collections::{BTreeMap, BTreeSet};

use openfnv_core::FormId;
use openfnv_world::World;

use super::{Locals, QuestScript, ScriptRuntime, script_of};
use crate::host::ScriptView;
use crate::state::{LockState, ObjectiveRuntime, QuestRuntime, ReferenceState};

impl ScriptRuntime {
    /// Captures the complete script runtime state for saving.
    #[must_use]
    pub fn snapshot(&self) -> ScriptSnapshot {
        let mut quests = Vec::new();
        let mut seen = BTreeSet::new();

        for (quest, state) in &self.shared.quests {
            let locals = self
                .shared
                .quest_locals
                .get(quest)
                .map(locals_snapshot)
                .unwrap_or_default();
            seen.insert(*quest);
            quests.push(build_quest_snapshot(*quest, state, locals));
        }

        for instance in &self.quests {
            if seen.insert(instance.quest) {
                let state = self
                    .shared
                    .quests
                    .get(&instance.quest)
                    .cloned()
                    .unwrap_or_default();
                let locals = locals_snapshot(&instance.locals);
                quests.push(build_quest_snapshot(instance.quest, &state, locals));
            }
        }

        let quest_locals = locals_entries(&self.shared.quest_locals);
        let reference_locals = locals_entries(&self.shared.reference_locals);

        ScriptSnapshot {
            globals: self
                .shared
                .globals
                .iter()
                .map(|(form, value)| GlobalSnapshot {
                    form: *form,
                    value: *value,
                })
                .collect(),
            quests,
            quest_locals,
            reference_locals,
            references: self
                .shared
                .references
                .iter()
                .map(|(form, state)| reference_snapshot(*form, state))
                .collect(),
            furniture: self
                .shared
                .furniture
                .iter()
                .map(|(actor, furniture)| FurnitureSnapshot {
                    actor: *actor,
                    furniture: *furniture,
                })
                .collect(),
            controls: self.shared.controls,
            auto_display_objectives: self.shared.auto_display_objectives,
            image_spaces: self.shared.image_spaces.clone(),
            player_scale: self.shared.player_scale,
            talking: self.shared.talking,
        }
    }

    /// Restores the script runtime state from a save snapshot.
    pub fn restore_snapshot(
        &mut self,
        world: &World,
        _view: &ScriptView,
        snapshot: &ScriptSnapshot,
    ) {
        self.shared.globals = snapshot
            .globals
            .iter()
            .map(|global| (global.form, global.value))
            .collect();
        self.shared.quests.clear();

        for quest in &snapshot.quests {
            let mut stages_done = BTreeSet::new();

            for stage in &quest.stages {
                stages_done.insert(*stage);
            }

            let mut objectives = BTreeMap::new();

            for objective in &quest.objectives {
                objectives.insert(
                    objective.index,
                    ObjectiveRuntime {
                        displayed: objective.displayed,
                        completed: objective.completed,
                    },
                );
            }

            self.shared.quests.insert(
                quest.quest,
                QuestRuntime {
                    running: quest.running,
                    completed: quest.completed,
                    stage: quest.stage,
                    stages_done,
                    objectives,
                },
            );
        }

        self.shared.quest_locals = snapshot
            .quest_locals
            .iter()
            .map(|entry| (entry.form, locals_from_snapshot(&entry.values)))
            .collect();
        self.shared.reference_locals = snapshot
            .reference_locals
            .iter()
            .map(|entry| (entry.form, locals_from_snapshot(&entry.values)))
            .collect();

        for state in self.shared.references.values_mut() {
            state.enabled = None;
            state.transform = None;
            state.scale = None;
            state.destroyed = None;
            state.open_state = None;
            state.default_open = None;
            state.lock = None;
            state.health = None;
        }

        for entry in &snapshot.references {
            let state = self.shared.references.entry(entry.form).or_default();
            state.enabled = entry.enabled;
            state.transform = entry.transform;
            state.scale = entry.scale;
            state.destroyed = entry.destroyed;
            state.open_state = entry.open_state;
            state.default_open = entry.default_open;
            state.lock = entry.lock.map(|lock| LockState {
                level: lock.level,
                locked: lock.locked,
                broken_stage: lock.broken_stage,
            });
            state.health = entry.health;
        }

        self.shared.furniture = snapshot
            .furniture
            .iter()
            .map(|entry| (entry.actor, entry.furniture))
            .collect();
        self.shared.controls = snapshot.controls;
        self.shared.auto_display_objectives = snapshot.auto_display_objectives;
        self.shared.image_spaces = snapshot.image_spaces.clone();
        self.shared.player_scale = snapshot.player_scale;
        self.shared.talking = snapshot.talking;
        self.shared.actions.clear();
        self.shared.remote_writes.clear();
        self.shared.queued_stages.clear();
        self.shared.quest_starts.clear();
        self.shared.quest_stops.clear();
        self.shared.pending_enabled = Default::default();
        self.shared.pending_disabled = Default::default();
        self.shared.pending_fade_disabled = Default::default();
        self.shared.queued_moves.clear();
        self.shared.weather_actions.clear();
        self.shared.time_multiplier = None;
        self.shared.player_transform = None;
        self.shared.button_pressed = -1;
        self.shared.action_ref = None;
        self.failed_reference_scripts.clear();
        self.reference_cell = None;
        self.reference_scripts.clear();

        for instance in &mut self.quests {
            instance.failed = false;

            let values = snapshot
                .quests
                .iter()
                .find(|entry| entry.quest == instance.quest)
                .map(|entry| entry.locals.as_slice())
                .filter(|values| !values.is_empty())
                .or_else(|| {
                    snapshot
                        .quest_locals
                        .iter()
                        .find(|entry| entry.form == instance.quest)
                        .map(|entry| entry.values.as_slice())
                });

            if let Some(values) = values {
                let mut locals = locals_from_snapshot(values);

                for value in values {
                    locals.set(value.id, value.value);
                }

                instance.locals = locals;
            }
        }

        for saved in &snapshot.quests {
            if self
                .quests
                .iter()
                .any(|instance| instance.quest == saved.quest)
            {
                continue;
            }

            let Some(form) = world.form(saved.quest) else {
                continue;
            };
            let Some(data) = world.quest_data(form) else {
                continue;
            };
            let Some(script_id) = data.script else {
                continue;
            };

            if script_of(world, script_id).is_none() {
                continue;
            }

            let values = saved
                .locals
                .as_slice()
                .is_empty()
                .then(|| {
                    snapshot
                        .quest_locals
                        .iter()
                        .find(|entry| entry.form == saved.quest)
                        .map(|entry| entry.values.as_slice())
                })
                .flatten()
                .unwrap_or(&saved.locals);
            let locals = locals_from_snapshot(values);
            self.shared
                .publish_quest_locals(saved.quest, script_id, &locals);
            self.quests.push(QuestScript::from_parts(
                saved.quest,
                script_id,
                locals,
                0.0,
                data.script_delay.max(0.0),
                0.0,
                1.0,
            ));
        }
    }
}

/// Builds one quest snapshot from runtime state and captured locals.
fn build_quest_snapshot(
    quest: FormId,
    state: &QuestRuntime,
    locals: Vec<LocalSnapshot>,
) -> QuestSnapshot {
    QuestSnapshot {
        quest,
        running: state.running,
        completed: state.completed,
        stage: state.stage,
        stages: state.stages_done.iter().copied().collect(),
        objectives: state
            .objectives
            .iter()
            .map(|(index, objective)| ObjectiveSnapshot {
                index: *index,
                displayed: objective.displayed,
                completed: objective.completed,
            })
            .collect(),
        locals,
    }
}

/// Captures every local map entry in form-key order.
fn locals_entries(map: &BTreeMap<FormId, Locals>) -> Vec<LocalsSnapshot> {
    map.iter()
        .map(|(form, locals)| LocalsSnapshot {
            form: *form,
            values: locals_snapshot(locals),
        })
        .collect()
}

/// Captures one local store as sorted variable entries.
fn locals_snapshot(locals: &Locals) -> Vec<LocalSnapshot> {
    locals.snapshot_values()
}

/// Rebuilds a local store from saved variable entries.
fn locals_from_snapshot(values: &[LocalSnapshot]) -> Locals {
    let mut locals = Locals::default();

    for value in values {
        locals.set(value.id, value.value);
    }

    locals
}

/// Captures one reference override record.
fn reference_snapshot(form: FormId, state: &ReferenceState) -> ReferenceSnapshot {
    ReferenceSnapshot {
        form,
        enabled: state.enabled,
        transform: state.transform,
        scale: state.scale,
        destroyed: state.destroyed,
        open_state: state.open_state,
        default_open: state.default_open,
        lock: state.lock.map(|lock| ReferenceLockSnapshot {
            level: lock.level,
            locked: lock.locked,
            broken_stage: lock.broken_stage,
        }),
        health: state.health,
        barter_gold: state.barter_gold,
        merchant_container: state.merchant_container,
        minimal_use: state.minimal_use,
    }
}
