//! Quest script instances, scheduling and active activator selection.

#[cfg(test)]
use std::collections::BTreeMap;

use openfnv_core::{FormId, Seconds};
use openfnv_data::{RecordKind, Script, ScriptReference};
use openfnv_world::World;

use super::host::{HostAdapter, PLAYER_REFERENCE, ScriptView, perform_move};
use super::state::{SharedState, TimeMultiplierAction, WeatherAction};
use crate::vm;
use crate::vm::bytecode;
use crate::vm::locals::Locals;

mod actors;
mod console;
mod inventory;
mod variables;

/// Original default for `fQuestScriptDelayTime`, in seconds.
const DEFAULT_QUEST_SCRIPT_DELAY: f32 = 5.0;

/// One enabled quest script instance and its delay timer.
struct QuestScript {
    /// Quest form that owns the script.
    quest: FormId,

    /// Script form being executed.
    script: FormId,

    /// Persistent local variable store.
    locals: Locals,

    /// Remaining seconds before the next run.
    delay: f32,

    /// Seconds accumulated while the delay counts down.
    buffer: f32,

    /// Quest-specific delay from `QUST` `DATA`, or zero for the default.
    own_delay: f32,

    /// Fallback delay for a quest without `DATA` override.
    default_delay: f32,

    /// Startup stagger fraction derived from the quest initialization counter.
    init_factor: f32,

    /// Whether this instance has entered its delay schedule.
    started: bool,

    /// Set after an error so the script is not run again.
    failed: bool,
}

/// Session-owned script locals, timers and dynamic reference state.
pub struct ScriptRuntime {
    /// Enabled start-game-enabled quest scripts in data-handler order.
    quests: Vec<QuestScript>,

    /// Dynamic globals and reference overrides shared by all scripts.
    shared: SharedState,

    /// Logical processor count selecting the queued script task path.
    processor_count: u32,

    /// Whether quest script processing is enabled.
    scripts_enabled: bool,
}

impl ScriptRuntime {
    /// Builds quest script instances from every enabled start-game quest.
    pub fn new(world: &World) -> Self {
        let mut quests = Vec::new();
        let mut skipped = 0usize;
        let mut init_counter = 0u32;

        for (quest_form, quest, script_id, script) in world.start_game_scripts() {
            // TODO(#26): run quest scripts once the remaining actor,
            // inventory, dialogue and quest-stage commands are implemented.
            let slot = init_counter;
            init_counter = init_counter.wrapping_add(1);

            if !bytecode::script_supported(script) || !references_supported(world, script) {
                skipped += 1;
                continue;
            }

            let Some(quest_id) = world.form_data(quest_form).map(|form| form.id()) else {
                continue;
            };
            let own_delay = quest.script_delay.max(0.0);
            let default_delay = DEFAULT_QUEST_SCRIPT_DELAY;
            let init_factor = stagger_factor(slot);
            let delay = if own_delay > 0.0 {
                0.0
            } else {
                default_delay * init_factor
            };

            quests.push(QuestScript {
                quest: quest_id,
                script: script_id,
                locals: Locals::from_script(script),
                delay,
                buffer: 0.0,
                own_delay,
                default_delay,
                init_factor,
                started: false,
                failed: false,
            });
        }

        if skipped > 0 {
            tracing::debug!(skipped, "quest scripts with unimplemented commands");
        }

        let mut shared = SharedState::default();

        for quest in &quests {
            shared.publish_quest_locals(quest.quest, quest.script, &quest.locals);
        }

        let processor_count = std::thread::available_parallelism()
            .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX));

        Self {
            quests,
            shared,
            processor_count,
            scripts_enabled: true,
        }
    }

    /// Overrides the logical processor count used by the script task queue.
    #[cfg(test)]
    pub(crate) fn set_processor_count(&mut self, count: u32) {
        self.processor_count = count.max(1);
    }

    /// Overrides the random seed used by script draws in tests.
    #[cfg(test)]
    pub(crate) fn set_random_seed(&mut self, seed: u32) {
        self.shared.random = crate::random::RandomGenerator::with_seed(seed);
    }

    /// Returns whether quest script processing is enabled.
    #[must_use]
    pub const fn script_processing_enabled(&self) -> bool {
        self.scripts_enabled
    }

    /// Toggles quest script processing and returns the new state.
    pub fn toggle_script_processing(&mut self) -> bool {
        self.scripts_enabled = !self.scripts_enabled;

        self.scripts_enabled
    }

    /// Drains the latest time multiplier action for the session to apply.
    pub fn take_time_multiplier_action(&mut self) -> Option<TimeMultiplierAction> {
        self.shared.time_multiplier.take()
    }

    /// Drains weather changes requested by scripts for the session to apply.
    pub fn take_weather_actions(&mut self) -> Vec<WeatherAction> {
        std::mem::take(&mut self.shared.weather_actions)
    }

    /// Updates the default quest script delay used for stagger and reloads.
    ///
    /// Before an instance first runs, its initial stagger delay follows the
    /// new default; after that only reloads use it.
    pub fn set_default_delay(&mut self, seconds: Seconds) {
        let seconds = seconds.value();
        let delay = if seconds.is_finite() && seconds >= 0.0 {
            seconds
        } else {
            0.0
        };

        for quest in &mut self.quests {
            quest.default_delay = delay;

            if !quest.started && quest.own_delay == 0.0 {
                quest.delay = delay * quest.init_factor;
            }
        }
    }

    /// Returns the configured default quest script delay for tests.
    #[cfg(test)]
    pub(crate) fn default_delay(&self) -> f32 {
        self.quests
            .first()
            .map_or(DEFAULT_QUEST_SCRIPT_DELAY, |quest| quest.default_delay)
    }

    /// Returns the current quest script delays for tests.
    #[cfg(test)]
    pub(crate) fn quest_delays(&self) -> Vec<f32> {
        self.quests.iter().map(|quest| quest.delay).collect()
    }

    /// Runs due quest scripts for one frame in quest-list order.
    pub fn update(&mut self, world: &mut World, delta: Seconds, view: &ScriptView) {
        if !self.scripts_enabled {
            return;
        }

        let elapsed = delta.value().max(0.0);
        let Self {
            quests,
            shared,
            processor_count,
            ..
        } = self;

        for quest in quests.iter_mut() {
            if let Some(delay) = shared.quest_delays.get(&quest.quest) {
                quest.own_delay = *delay;
            }
        }

        for quest in quests.iter_mut() {
            if quest.failed {
                continue;
            }

            let Some(script) = script_of(world, quest.script).cloned() else {
                continue;
            };

            quest.started = true;

            if !delay_elapsed(quest, elapsed) {
                continue;
            }

            let seconds = f64::from(if quest.buffer > 0.0 {
                quest.buffer
            } else {
                elapsed
            });
            let mut host = HostAdapter {
                world: &mut *world,
                view,
                shared,
                seconds_passed: seconds,
                processor_count: *processor_count,
            };

            let result = vm::run_script(&script, &mut quest.locals, &mut host);

            if quest.locals.take_dirty() {
                shared.publish_quest_locals(quest.quest, quest.script, &quest.locals);
            }

            match result {
                Ok(()) => reload_delay(quest, shared),
                Err(error) => {
                    tracing::warn!(
                        quest = quest.quest.raw(),
                        script = quest.script.raw(),
                        ?error,
                        "script stopped"
                    );
                    quest.failed = true;
                }
            }
        }

        drain_post_frame(&*world, view, shared, *processor_count);
    }

    /// Returns a shared global override when a script wrote the global.
    #[must_use]
    pub fn global_override(&self, form: FormId) -> Option<f32> {
        self.shared.globals.get(&form).copied()
    }

    /// Returns how many quest script instances passed the support screen.
    #[cfg(test)]
    pub(crate) fn quest_count(&self) -> usize {
        self.quests.len()
    }

    /// Returns one reference transform override for tests.
    #[cfg(test)]
    pub(crate) fn reference_transform(&self, form: FormId) -> Option<openfnv_data::Transform> {
        self.shared.references.get(&form)?.transform
    }

    /// Returns one reference enabled override for tests.
    #[cfg(test)]
    pub(crate) fn reference_enabled_override(&self, form: FormId) -> Option<bool> {
        self.shared.references.get(&form)?.enabled
    }

    /// Returns quest processing delay overrides for tests.
    #[cfg(test)]
    pub(crate) fn quest_delay_overrides(&self) -> BTreeMap<FormId, f32> {
        self.shared.quest_delays.clone()
    }

    /// Returns how many quest-local snapshots have been published for tests.
    ///
    /// Initial construction publishes each quest once; unchanged runs add none.
    #[cfg(test)]
    pub(crate) fn quest_local_snapshot_updates(&self) -> usize {
        self.shared.quest_local_snapshot_updates
    }

    /// Returns how many copy-on-write local maps were copied for tests.
    ///
    /// Each changed run copies its quest map once before publishing; unchanged
    /// runs do not copy their map.
    #[cfg(test)]
    pub(crate) fn local_map_copies(&self) -> usize {
        self.quests
            .iter()
            .map(|quest| quest.locals.map_copy_count())
            .sum()
    }

    /// Returns script-enabled activator references with their models.
    pub fn active_activators(&self, world: &World) -> Vec<super::ActiveActivator> {
        let mut active = Vec::new();

        for (id, state) in &self.shared.references {
            if state.enabled != Some(true) {
                continue;
            }

            let Some(form) = world.form(*id) else {
                continue;
            };
            let Some(reference) = world
                .reference_by_form(form)
                .and_then(|handle| world.reference(handle))
            else {
                continue;
            };
            let base = reference.base();
            let Some(base_data) = world.form_data(base) else {
                continue;
            };

            if base_data.kind() != RecordKind::Activator {
                continue;
            }

            let Some(model) = world
                .static_data(base)
                .and_then(|data| data.model.as_deref())
                .filter(|model| !model.is_empty())
            else {
                continue;
            };

            active.push(super::ActiveActivator {
                form: *id,
                model: model.to_string(),
                transform: state.transform.unwrap_or(reference.data().transform),
                scale: state.scale.unwrap_or(reference.data().scale),
            });
        }

        active
    }
}

/// Returns whether direct form references resolve to loaded forms.
///
/// The loader has already resolved every `SCRO` form ID, so a missing form is
/// the only unsupported direct reference. Commands still enforce the kind
/// each parameter expects when they execute.
fn references_supported(world: &World, script: &Script) -> bool {
    script.references.iter().all(|reference| match reference {
        ScriptReference::Variable { .. } => true,
        ScriptReference::Form { form } if *form == PLAYER_REFERENCE => true,
        ScriptReference::Form { form } => world.form(*form).is_some(),
    })
}

/// Returns one script component by form ID.
fn script_of(world: &World, script: FormId) -> Option<&Script> {
    let form = world.form(script)?;

    world.script_data(form)
}

/// Advances one quest instance delay and reports whether it may run.
fn delay_elapsed(quest: &mut QuestScript, elapsed: f32) -> bool {
    if quest.delay <= 0.0 {
        return true;
    }

    quest.delay -= elapsed;
    quest.buffer += elapsed;

    quest.delay <= 0.0
}

/// Returns the retail startup stagger fraction for one initialization slot.
fn stagger_factor(counter: u32) -> f32 {
    if counter.is_multiple_of(256) {
        return 1.0;
    }

    let bits = counter & 0xff;

    (0..8u32)
        .filter(|bit| bits & (1 << bit) != 0)
        .map(|bit| 1.0 / f64::from(1u32 << (bit + 1)) as f32)
        .sum()
}

/// Reloads the delay and clears the seconds buffer after a clean run.
fn reload_delay(quest: &mut QuestScript, shared: &SharedState) {
    if let Some(delay) = shared.quest_delays.get(&quest.quest) {
        quest.own_delay = *delay;
    }

    if quest.default_delay > 0.0 {
        let reload = if quest.own_delay > 0.0 {
            quest.own_delay
        } else {
            quest.default_delay
        };

        quest.delay += reload;
    } else {
        quest.delay = 0.0;
    }

    quest.buffer = 0.0;
}

/// Runs deferred reference actions, then queued tasks, once per frame.
fn drain_post_frame(
    world: &World,
    view: &ScriptView,
    shared: &mut SharedState,
    processor_count: u32,
) {
    while let Some(form) = shared.pending_enabled.pop_newest() {
        shared.references.entry(form).or_default().enabled = Some(true);
    }

    while let Some(form) = shared.pending_disabled.pop_newest() {
        shared.references.entry(form).or_default().enabled = Some(false);
    }

    // The session has no fade nodes yet, so every faded reference passes the
    // retail "no fade node or not visible" completion check on this frame.
    while let Some(form) = shared.pending_fade_disabled.pop_newest() {
        shared.references.entry(form).or_default().enabled = Some(false);
    }

    if processor_count <= 1 {
        return;
    }

    let moves = std::mem::take(&mut shared.queued_moves);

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
