//! Conversion between runtime script/opening state and saved state.

use openfnv_obscript::{
    FurnitureSnapshot, GlobalSnapshot, LocalSnapshot, LocalsSnapshot, ObjectiveSnapshot,
    QuestSnapshot, ReferenceLockSnapshot, ReferenceSnapshot, ScriptSnapshot,
};
use openfnv_save::{
    ChangedGlobal, SaveOpeningState, SaveScriptState, SavedControls, SavedFurniture,
    SavedLocalValue, SavedLocals, SavedLockState, SavedObjective, SavedQuestState,
    SavedReferenceOverride,
};

use super::super::Session;

/// Script runtime and opening presentation state captured for one save.
pub(crate) struct SavedScript {
    /// Quest, script, control and timing snapshot written to `SaveState::script`.
    pub(crate) script: SaveScriptState,

    /// Opening dialogue triggers written to `SaveState::opening`.
    pub(crate) opening: SaveOpeningState,
}

impl SavedScript {
    /// Captures script and opening state for the save document.
    pub(crate) fn from_session(session: &Session) -> Self {
        let snapshot = session.script.snapshot();

        let script = SaveScriptState {
            globals: snapshot
                .globals
                .iter()
                .map(|entry| ChangedGlobal {
                    form: entry.form,
                    value: entry.value,
                })
                .collect(),
            quests: snapshot.quests.iter().map(save_quest).collect(),
            quest_locals: snapshot.quest_locals.iter().map(save_locals).collect(),
            reference_locals: snapshot.reference_locals.iter().map(save_locals).collect(),
            references: snapshot.references.iter().map(save_reference).collect(),
            furniture: snapshot
                .furniture
                .iter()
                .map(|entry| SavedFurniture {
                    actor: entry.actor,
                    furniture: entry.furniture,
                })
                .collect(),
            controls: SavedControls {
                movement: snapshot.controls.movement,
                pipboy: snapshot.controls.pipboy,
                fighting: snapshot.controls.fighting,
                pov: snapshot.controls.pov,
                looking: snapshot.controls.looking,
                rollover: snapshot.controls.rollover,
                sneaking: snapshot.controls.sneaking,
            },
            auto_display_objectives: snapshot.auto_display_objectives,
            image_spaces: snapshot.image_spaces.clone(),
            player_scale: snapshot.player_scale,
            talking: snapshot.talking,
            time_multiplier: Some(session.global_time_multiplier()),
            audio_ignore_time_multiplier: session.audio_ignores_time_multiplier(),
        };

        let opening = SaveOpeningState {
            said_once: session.dialogue.said_once.iter().copied().collect(),
            exit_conversation_started: session.exit_conversation_started,
            triggers: session.opening_triggers.iter().copied().collect(),
        };

        Self { script, opening }
    }
}

impl Session {
    /// Restores script and opening runtime state from saved fields.
    pub(crate) fn restore_script(&mut self, saved: &SaveScriptState, opening: &SaveOpeningState) {
        let view = self.script_view();
        let snapshot = restore_snapshot(saved);

        if let Some(view) = view {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            self.script.restore_snapshot(&world, &view, &snapshot);
        }

        if let Some(multiplier) = saved.time_multiplier {
            self.set_global_time_multiplier(multiplier, saved.audio_ignore_time_multiplier);
        }

        self.dialogue.said_once = opening.said_once.iter().copied().collect();
        self.exit_conversation_started = opening.exit_conversation_started;
        self.opening_triggers = opening.triggers.iter().copied().collect();
        self.dialogue.active = None;
        self.dialogue.topics.clear();
        self.dialogue.pending.clear();
        self.dialogue.follow_up.clear();
        self.dialogue.next_topics.clear();
        self.opening_ui = Default::default();
    }
}

/// Rebuilds the runtime script snapshot from saved script fields.
fn restore_snapshot(saved: &SaveScriptState) -> ScriptSnapshot {
    ScriptSnapshot {
        globals: restore_globals(&saved.globals),
        quests: saved.quests.iter().map(restore_quest).collect(),
        quest_locals: saved.quest_locals.iter().map(restore_locals).collect(),
        reference_locals: saved.reference_locals.iter().map(restore_locals).collect(),
        references: saved.references.iter().map(restore_reference).collect(),
        furniture: restore_furniture(&saved.furniture),
        controls: openfnv_obscript::DisabledControls {
            movement: saved.controls.movement,
            pipboy: saved.controls.pipboy,
            fighting: saved.controls.fighting,
            pov: saved.controls.pov,
            looking: saved.controls.looking,
            rollover: saved.controls.rollover,
            sneaking: saved.controls.sneaking,
        },
        auto_display_objectives: saved.auto_display_objectives,
        image_spaces: saved.image_spaces.clone(),
        player_scale: saved.player_scale,
        talking: saved.talking,
    }
}

/// Rebuilds runtime global override snapshots from saved global entries.
fn restore_globals(globals: &[ChangedGlobal]) -> Vec<GlobalSnapshot> {
    globals
        .iter()
        .map(|global| GlobalSnapshot {
            form: global.form,
            value: global.value,
        })
        .collect()
}

/// Rebuilds runtime furniture snapshots from saved furniture entries.
fn restore_furniture(furniture: &[SavedFurniture]) -> Vec<FurnitureSnapshot> {
    furniture
        .iter()
        .map(|entry| FurnitureSnapshot {
            actor: entry.actor,
            furniture: entry.furniture,
        })
        .collect()
}

/// Converts one runtime quest snapshot into saved quest fields.
fn save_quest(quest: &QuestSnapshot) -> SavedQuestState {
    SavedQuestState {
        quest: quest.quest,
        running: quest.running,
        completed: quest.completed,
        stage: quest.stage,
        stages: quest.stages.clone(),
        objectives: quest
            .objectives
            .iter()
            .map(|objective| SavedObjective {
                index: objective.index,
                displayed: objective.displayed,
                completed: objective.completed,
            })
            .collect(),
    }
}

/// Rebuilds a runtime quest snapshot from saved quest fields.
fn restore_quest(quest: &SavedQuestState) -> QuestSnapshot {
    QuestSnapshot {
        quest: quest.quest,
        stage: quest.stage,
        running: quest.running,
        completed: quest.completed,
        objectives: quest
            .objectives
            .iter()
            .map(|objective| ObjectiveSnapshot {
                index: objective.index,
                displayed: objective.displayed,
                completed: objective.completed,
            })
            .collect(),
        stages: quest.stages.clone(),
        locals: Vec::new(),
    }
}

/// Converts one local snapshot into saved variable entries.
fn save_locals(locals: &LocalsSnapshot) -> SavedLocals {
    SavedLocals {
        form: locals.form,
        values: locals
            .values
            .iter()
            .map(|value| SavedLocalValue {
                id: value.id,
                value: value.value,
            })
            .collect(),
    }
}

/// Rebuilds one local snapshot from saved variable entries.
fn restore_locals(locals: &SavedLocals) -> LocalsSnapshot {
    LocalsSnapshot {
        values: locals
            .values
            .iter()
            .map(|value| LocalSnapshot {
                id: value.id,
                value: value.value,
            })
            .collect(),
        form: locals.form,
    }
}

/// Converts one reference override snapshot into saved fields.
fn save_reference(reference: &ReferenceSnapshot) -> SavedReferenceOverride {
    SavedReferenceOverride {
        form: reference.form,
        enabled: reference.enabled,
        transform: reference.transform,
        scale: reference.scale,
        destroyed: reference.destroyed,
        open_state: reference.open_state,
        default_open: reference.default_open,
        lock: reference.lock.map(|lock| SavedLockState {
            level: lock.level,
            locked: lock.locked,
            broken_stage: lock.broken_stage,
        }),
        health: reference.health,
    }
}

/// Rebuilds one reference override snapshot from saved fields.
fn restore_reference(reference: &SavedReferenceOverride) -> ReferenceSnapshot {
    ReferenceSnapshot {
        form: reference.form,
        scale: reference.scale,
        transform: reference.transform,
        enabled: reference.enabled,
        destroyed: reference.destroyed,
        open_state: reference.open_state,
        default_open: reference.default_open,
        lock: reference.lock.map(|lock| ReferenceLockSnapshot {
            level: lock.level,
            locked: lock.locked,
            broken_stage: lock.broken_stage,
        }),
        health: reference.health,
        barter_gold: None,
        merchant_container: None,
        minimal_use: None,
    }
}
