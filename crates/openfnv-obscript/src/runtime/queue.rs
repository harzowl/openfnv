//! Quest completion queues, remote writes, stage scripts and post-frame drains.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::{Script, ScriptReference};
use openfnv_world::World;

use super::super::host::{HostAdapter, perform_move};
use super::super::state::{RemoteVariableKey, SharedState};
use super::super::vm;
use super::{DEFAULT_QUEST_SCRIPT_DELAY, Locals, QuestScript, ScriptView};
use crate::host::PLAYER_REFERENCE;

/// Applies one map of remote writes to a local store.
fn apply_remote_values(locals: &mut Locals, values: &BTreeMap<RemoteVariableKey, f64>) {
    for (&key, &value) in values {
        let stored = if key.kind == b'f' {
            value
        } else {
            f64::from(crate::vm::double_to_int(value))
        };

        locals.set(u32::from(key.id), stored);
    }
}

/// Applies remote script-local writes to matching quest instances.
pub(super) fn apply_remote_writes(quests: &mut [QuestScript], shared: &mut SharedState) {
    if shared.global_vars.remote_writes.is_empty() {
        return;
    }

    let writes = std::mem::take(&mut shared.global_vars.remote_writes);

    for (target, values) in writes {
        for quest in quests
            .iter_mut()
            .filter(|quest| quest.quest == target || quest.script == target)
        {
            apply_remote_values(&mut quest.locals, &values);
            quest.locals.take_dirty();
            shared.publish_quest_locals(quest.quest, quest.script, &quest.locals);
        }

        if let Some(locals) = shared.global_vars.reference_locals.get_mut(&target) {
            apply_remote_values(locals, &values);
            locals.take_dirty();

            let snapshot = locals.clone();
            shared.publish_quest_locals(target, target, &snapshot);
        }
    }
}

/// Runs one full quest drain pass after scripts queued requests or writes.
pub(super) fn settle_quest_scripts(
    world: &mut World,
    view: &ScriptView,
    quests: &mut Vec<QuestScript>,
    shared: &mut SharedState,
    processor_count: u32,
) {
    process_quest_requests(quests, world, shared);
    apply_remote_writes(quests, shared);
    drain_stage_scripts(world, view, quests, shared, processor_count);
    process_quest_requests(quests, world, shared);
    apply_remote_writes(quests, shared);
    drain_post_frame(world, view, shared, processor_count);
}

/// Updates runtime quest flags for script stop requests.
fn apply_quest_stops(shared: &mut SharedState, stops: Vec<FormId>) {
    for quest_id in stops {
        if let Some(state) = shared.quest_state.quests.get_mut(&quest_id) {
            state.running = false;
        }
    }
}

/// Marks one started quest running and creates its instance when absent.
fn start_quest_instance(
    quests: &mut Vec<QuestScript>,
    world: &World,
    shared: &mut SharedState,
    quest_id: FormId,
) {
    if let Some(state) = shared.quest_state.quests.get_mut(&quest_id) {
        state.running = true;
    }

    if quests.iter().any(|instance| instance.quest == quest_id) {
        return;
    }

    let Some(quest_form) = world.form(quest_id) else {
        return;
    };
    let Some(data) = world.quest_data(quest_form) else {
        return;
    };
    let Some(script_id) = data.script else {
        return;
    };
    let Some(script) = script_of(world, script_id) else {
        return;
    };

    if !references_supported(world, script) {
        return;
    }

    let own_delay = data.script_delay.max(0.0);
    let locals = Locals::from_script(script);

    shared.publish_quest_locals(quest_id, script_id, &locals);
    quests.push(QuestScript::from_parts(
        quest_id,
        script_id,
        locals,
        0.0,
        own_delay,
        DEFAULT_QUEST_SCRIPT_DELAY,
        1.0,
    ));
}

/// Creates script instances for quests started by scripts.
pub(super) fn process_quest_requests(
    quests: &mut Vec<QuestScript>,
    world: &World,
    shared: &mut SharedState,
) {
    let starts = std::mem::take(&mut shared.quest_state.quest_starts);
    let stops = std::mem::take(&mut shared.quest_state.quest_stops);

    apply_quest_stops(shared, stops);

    for quest_id in starts {
        start_quest_instance(quests, world, shared, quest_id);
    }
}

/// Runs queued stage scripts until the queue is empty.
pub(super) fn drain_stage_scripts(
    world: &mut World,
    view: &ScriptView,
    quests: &mut [QuestScript],
    shared: &mut SharedState,
    processor_count: u32,
) {
    let mut budget = 512usize;

    while budget > 0 {
        budget -= 1;

        let Some(queued) = shared.quest_state.queued_stages.pop_front() else {
            break;
        };
        let script = world
            .form(queued.quest)
            .and_then(|handle| world.quest_data(handle))
            .and_then(|quest| quest.stage(queued.stage))
            .and_then(|stage| stage.script.clone());

        let Some(script) = script else {
            continue;
        };

        let mut locals = Locals::from_script(&script);
        let mut host = HostAdapter::with_default_timing(&mut *world, view, shared, processor_count);

        if let Err(error) = vm::run_script(&script, &mut locals, &mut host) {
            tracing::warn!(
                quest = queued.quest.raw(),
                stage = queued.stage,
                ?error,
                "stage script stopped"
            );
        }

        if shared.global_vars.remote_writes.is_empty() {
            continue;
        }

        apply_remote_writes(quests, shared);
    }
}

/// Returns whether direct form references resolve to loaded forms.
///
/// The loader has already resolved every `SCRO` form ID, so a missing form is
/// the only unsupported direct reference. Commands still enforce the kind
/// each parameter expects when they execute.
pub(super) fn references_supported(world: &World, script: &Script) -> bool {
    script.references.iter().all(|reference| match reference {
        ScriptReference::Variable { .. } => true,
        ScriptReference::Form { form } if *form == PLAYER_REFERENCE => true,
        ScriptReference::Form { form } => world.form(*form).is_some(),
    })
}

/// Returns one script component by form ID.
pub(super) fn script_of(world: &World, script: FormId) -> Option<&Script> {
    let form = world.form(script)?;

    world.script_data(form)
}

impl QuestScript {
    /// Advances one quest instance delay and reports whether it may run.
    pub(super) fn delay_elapsed(&mut self, elapsed: f32) -> bool {
        if self.delay <= 0.0 {
            return true;
        }

        self.delay -= elapsed;
        self.buffer += elapsed;

        self.delay <= 0.0
    }
}

/// Returns the retail startup stagger fraction for one initialization slot.
pub(super) fn stagger_factor(counter: u32) -> f32 {
    if counter.is_multiple_of(256) {
        return 1.0;
    }

    let bits = counter & 0xff;

    (0..8u32)
        .filter(|bit| bits & (1 << bit) != 0)
        .map(|bit| 1.0 / f64::from(1u32 << (bit + 1)) as f32)
        .sum()
}

impl QuestScript {
    /// Reloads the delay and clears the seconds buffer after a clean run.
    pub(super) fn reload_delay(&mut self, shared: &SharedState) {
        if let Some(delay) = shared.quest_state.quest_delays.get(&self.quest) {
            self.own_delay = *delay;
        }

        if self.default_delay > 0.0 {
            let reload = if self.own_delay > 0.0 {
                self.own_delay
            } else {
                self.default_delay
            };

            self.delay += reload;
        } else {
            self.delay = 0.0;
        }

        self.buffer = 0.0;
    }
}

/// Applies deferred reference moves after pending enable lists drain.
fn drain_queued_moves(world: &World, view: &ScriptView, shared: &mut SharedState) {
    let moves = std::mem::take(&mut shared.reference_state.queued_moves);

    for queued in moves {
        if let Err(error) = perform_move(
            world,
            view,
            shared,
            queued.form,
            queued.target,
            queued.offset,
        ) {
            tracing::warn!(
                form = queued.form.raw(),
                target = queued.target.raw(),
                ?error,
                "queued move failed"
            );
        }
    }
}

/// Runs deferred reference actions, then queued tasks, once per frame.
pub(super) fn drain_post_frame(
    world: &World,
    view: &ScriptView,
    shared: &mut SharedState,
    processor_count: u32,
) {
    while let Some(form) = shared.reference_state.pending_enabled.pop_newest() {
        shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .enabled = Some(true);
    }

    while let Some(form) = shared.reference_state.pending_disabled.pop_newest() {
        shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .enabled = Some(false);
    }

    // The session has no fade nodes yet, so every faded reference passes the
    // retail "no fade node or not visible" completion check on this frame.
    while let Some(form) = shared.reference_state.pending_fade_disabled.pop_newest() {
        shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .enabled = Some(false);
    }

    if processor_count <= 1 {
        return;
    }

    drain_queued_moves(world, view, shared);
}
