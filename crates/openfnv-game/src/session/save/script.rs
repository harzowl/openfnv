//! Conversion between runtime script/opening state and saved state.

use openfnv_obscript::{
    LocalSnapshot, LocalsSnapshot, ObjectiveSnapshot, QuestSnapshot, ReferenceSnapshot,
    ScriptSnapshot,
};
use openfnv_save::{
    ChangedGlobal, SaveOpeningState, SaveScriptState, SavedActorAi, SavedControls, SavedFurniture,
    SavedLocalValue, SavedLocals, SavedLockState, SavedObjective, SavedQuestState,
    SavedReferenceOverride,
};

use super::super::ai_state::ActorAiSnapshot;

use super::super::Session;

/// Captures script and opening state for the save document.
pub(crate) fn save_script(session: &Session) -> (SaveScriptState, SaveOpeningState) {
    let snapshot = session.script.snapshot();
    let script = save_script_state(session, &snapshot);
    let opening = save_opening_state(session);

    (script, opening)
}

/// Converts the runtime script snapshot into saved script fields.
fn save_script_state(
    session: &Session,
    snapshot: &openfnv_obscript::ScriptSnapshot,
) -> SaveScriptState {
    SaveScriptState {
        globals: snapshot
            .globals
            .iter()
            .map(|(form, value)| ChangedGlobal {
                form: *form,
                value: *value,
            })
            .collect(),
        quests: snapshot.quests.iter().map(save_quest).collect(),
        quest_locals: snapshot.quest_locals.iter().map(save_locals).collect(),
        reference_locals: snapshot.reference_locals.iter().map(save_locals).collect(),
        references: snapshot.references.iter().map(save_reference).collect(),
        furniture: snapshot
            .furniture
            .iter()
            .map(|(actor, furniture)| SavedFurniture {
                actor: *actor,
                furniture: *furniture,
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
        time_multiplier: Some(session.global_time_multiplier),
        audio_ignore_time_multiplier: session.audio_ignore_time_multiplier,
    }
}

/// Converts opening dialogue, trigger and actor AI state into saved fields.
fn save_opening_state(session: &Session) -> SaveOpeningState {
    let actor_ai = session
        .ai_snapshot()
        .into_iter()
        .map(|entry| SavedActorAi {
            actor: entry.actor,
            script_package: entry.script_package,
            package: entry.package,
            idle: entry.idle,
            look_target: entry.look_target,
        })
        .collect();

    SaveOpeningState {
        said_once: session.dialogue.said_once.iter().copied().collect(),
        exit_conversation_started: session.exit_conversation_started,
        triggers: session.opening_triggers.iter().copied().collect(),
        actor_ai,
        tutorial_flags: session.tutorial_flags(),
    }
}

/// Restores script and opening runtime state from saved fields.
pub(crate) fn restore_script(
    session: &mut Session,
    saved: &SaveScriptState,
    opening: &SaveOpeningState,
) {
    if let Some(view) = session.script_view() {
        restore_script_snapshot(session, saved, &view);
    }

    if let Some(multiplier) = saved.time_multiplier {
        session.set_global_time_multiplier(multiplier, saved.audio_ignore_time_multiplier);
    }

    restore_opening_state(session, opening);
}

/// Restores the script runtime snapshot while its current view is available.
fn restore_script_snapshot(
    session: &mut Session,
    saved: &SaveScriptState,
    view: &openfnv_obscript::ScriptView,
) {
    let snapshot = ScriptSnapshot {
        globals: saved
            .globals
            .iter()
            .map(|global| (global.form, global.value))
            .collect(),
        quests: saved.quests.iter().map(restore_quest).collect(),
        quest_locals: saved.quest_locals.iter().map(restore_locals).collect(),
        reference_locals: saved.reference_locals.iter().map(restore_locals).collect(),
        references: saved.references.iter().map(restore_reference).collect(),
        furniture: saved
            .furniture
            .iter()
            .map(|entry| (entry.actor, entry.furniture))
            .collect(),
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
    };
    let world = session
        .world
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    session.script.restore_snapshot(&world, view, &snapshot);
}

/// Restores dialogue, trigger and actor AI opening state.
fn restore_opening_state(session: &mut Session, opening: &SaveOpeningState) {
    session.opening_started = true;
    session.dialogue.said_once = opening.said_once.iter().copied().collect();
    session.exit_conversation_started = opening.exit_conversation_started;
    session.opening_triggers = opening.triggers.iter().copied().collect();

    let ai = opening
        .actor_ai
        .iter()
        .map(|entry| ActorAiSnapshot {
            actor: entry.actor,
            script_package: entry.script_package,
            package: entry.package,
            idle: entry.idle,
            look_target: entry.look_target,
        })
        .collect::<Vec<_>>();

    session.restore_ai_snapshot(&ai);
    session.dialogue.active = None;
    session.dialogue.topics.clear();
    session.dialogue.pending.clear();
    session.dialogue.follow_up.clear();
    session.dialogue.next_topics.clear();
    session.opening_ui = Default::default();
    session.opening_ui.seen_messages = opening.tutorial_flags.iter().copied().collect();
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
        lock: reference
            .lock
            .map(|(level, locked, broken_stage)| SavedLockState {
                level,
                locked,
                broken_stage,
            }),
        health: reference.health,
    }
}

/// Rebuilds one reference override snapshot from saved fields.
fn restore_reference(reference: &SavedReferenceOverride) -> ReferenceSnapshot {
    let lock = reference
        .lock
        .map(|lock| (lock.level, lock.locked, lock.broken_stage));

    ReferenceSnapshot {
        form: reference.form,
        scale: reference.scale,
        transform: reference.transform,
        enabled: reference.enabled,
        destroyed: reference.destroyed,
        open_state: reference.open_state,
        default_open: reference.default_open,
        lock,
        health: reference.health,
        barter_gold: None,
        merchant_container: None,
        minimal_use: None,
    }
}
