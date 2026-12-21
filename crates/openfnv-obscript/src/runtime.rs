//! Quest script instances, scheduling and active activator selection.

#[cfg(test)]
use std::collections::BTreeMap;

use openfnv_core::{FormId, Seconds};
use openfnv_data::RecordKind;
use openfnv_world::World;

use super::host::{HostAdapter, PLAYER_REFERENCE, ScriptView};
use super::state::{
    DisabledControls, PlayerProfile, QuestRuntime, ScriptAction, SharedState, TimeMultiplierAction,
    WeatherAction,
};
use crate::vm;
use crate::vm::bytecode;
use crate::vm::locals::Locals;

mod actors;
mod condition;
mod console;
mod inventory;
mod opening;
mod quest;
mod queue;
mod settings;
mod snapshot;
mod variables;

use queue::*;
use settings::RuntimeSettings;

pub use snapshot::{
    FurnitureSnapshot, GlobalSnapshot, LocalSnapshot, LocalsSnapshot, ObjectiveSnapshot,
    QuestSnapshot, QuestSnapshotProgress, ReferenceExtraOverrides, ReferenceLockSnapshot,
    ReferenceShapeOverrides, ReferenceSnapshot, ScriptSnapshot, ScriptSnapshotFlags, SnapshotValue,
};

/// Original default for `fQuestScriptDelayTime`, in seconds.
const DEFAULT_QUEST_SCRIPT_DELAY: f32 = 5.0;

/// Timing, delay, stagger and failure flags for one quest script instance.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct QuestScriptState {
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

/// One enabled quest script instance and its delay timer.
struct QuestScript {
    /// Quest form that owns the script.
    quest: FormId,

    /// Script form being executed.
    script: FormId,

    /// Persistent local variable store.
    locals: Locals,

    /// Timing, delay, stagger and failure state.
    state: QuestScriptState,
}

impl std::ops::Deref for QuestScript {
    type Target = QuestScriptState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl std::ops::DerefMut for QuestScript {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

/// Session-owned script locals, timers and dynamic reference state.
pub struct ScriptRuntime {
    /// Enabled start-game-enabled quest scripts in data-handler order.
    quests: Vec<QuestScript>,

    /// Dynamic globals and reference overrides shared by all scripts.
    shared: SharedState,

    /// Processor count and quest-script processing switch.
    settings: RuntimeSettings,

    /// Scripted references in the current cell in discovery order.
    reference_scripts: Vec<opening::ReferenceScript>,

    /// Cell for which `reference_scripts` was collected.
    reference_cell: Option<FormId>,

    /// Reference scripts that failed with an unsupported command.
    failed_reference_scripts: std::collections::BTreeSet<FormId>,
}

impl ScriptRuntime {
    /// Builds quest script instances from every enabled start-game quest.
    pub fn new(world: &World) -> Self {
        let mut quests = Vec::new();
        let mut skipped = 0usize;
        let mut init_counter = 0u32;

        for openfnv_world::StartGameScript {
            link,
            quest,
            script_id,
            script,
        } in world.start_game_scripts()
        {
            // TODO(#26): run quest scripts once the remaining actor,
            // inventory, dialogue and quest-stage commands are implemented.
            let slot = init_counter;
            init_counter = init_counter.wrapping_add(1);

            if !bytecode::script_supported(script) || !references_supported(world, script) {
                skipped += 1;
                continue;
            }

            let Some(quest_id) = world.form_data(link.handle).map(|form| form.id()) else {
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

            quests.push(QuestScript::from_parts(
                quest_id,
                script_id,
                Locals::from_script(script),
                delay,
                own_delay,
                default_delay,
                init_factor,
            ));
        }

        if skipped > 0 {
            tracing::debug!(skipped, "quest scripts with unimplemented commands");
        }

        let mut shared = SharedState::default();

        for quest in &quests {
            shared.publish_quest_locals(quest.quest, quest.script, &quest.locals);
            shared.quest_state.quests.insert(
                quest.quest,
                QuestRuntime {
                    running: true,
                    ..QuestRuntime::default()
                },
            );
        }

        let processor_count = std::thread::available_parallelism()
            .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX));

        Self {
            quests,
            shared,
            settings: RuntimeSettings {
                processor_count,
                scripts_enabled: true,
            },
            reference_scripts: Vec::new(),
            reference_cell: None,
            failed_reference_scripts: std::collections::BTreeSet::new(),
        }
    }

    /// Overrides the logical processor count used by the script task queue.
    #[cfg(test)]
    pub(crate) fn set_processor_count(&mut self, count: u32) {
        self.settings.processor_count = count.max(1);
    }

    /// Overrides the random seed used by script draws in tests.
    #[cfg(test)]
    pub(crate) fn set_random_seed(&mut self, seed: u32) {
        self.shared.clock.random = crate::random::RandomGenerator::with_seed(seed);
    }

    /// Returns whether quest script processing is enabled.
    #[must_use]
    pub const fn script_processing_enabled(&self) -> bool {
        self.settings.scripts_enabled
    }

    /// Toggles quest script processing and returns the new state.
    pub fn toggle_script_processing(&mut self) -> bool {
        self.settings.scripts_enabled = !self.settings.scripts_enabled;

        self.settings.scripts_enabled
    }

    /// Drains the latest time multiplier action for the session to apply.
    pub fn take_time_multiplier_action(&mut self) -> Option<TimeMultiplierAction> {
        self.shared.clock.time_multiplier.take()
    }

    /// Drains weather changes requested by scripts for the session to apply.
    pub fn take_weather_actions(&mut self) -> Vec<WeatherAction> {
        std::mem::take(&mut self.shared.reference_state.weather_actions)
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
        if !self.settings.scripts_enabled {
            return;
        }

        let elapsed = delta.value().max(0.0);
        let Self {
            quests,
            shared,
            settings,
            ..
        } = self;

        for quest in quests.iter_mut() {
            if let Some(delay) = shared.quest_state.quest_delays.get(&quest.quest) {
                quest.own_delay = *delay;
            }
        }

        for quest in quests.iter_mut() {
            if quest.failed {
                continue;
            }

            if shared
                .quest_state
                .quests
                .get(&quest.quest)
                .is_some_and(|state| !state.running)
            {
                continue;
            }

            let Some(script) = script_of(world, quest.script).cloned() else {
                continue;
            };

            quest.started = true;

            if !quest.delay_elapsed(elapsed) {
                continue;
            }

            let seconds = f64::from(if quest.buffer > 0.0 {
                quest.buffer
            } else {
                elapsed
            });
            let mut host =
                HostAdapter::timed(&mut *world, view, shared, seconds, settings.processor_count);

            let result = vm::run_script(&script, &mut quest.locals, &mut host);

            if quest.locals.take_dirty() {
                shared.publish_quest_locals(quest.quest, quest.script, &quest.locals);
            }

            match result {
                Ok(()) => quest.reload_delay(shared),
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

        settle_quest_scripts(world, view, quests, shared, settings.processor_count);
        self.update_reference_scripts(world, view, elapsed);

        let Self {
            quests,
            shared,
            settings,
            ..
        } = self;
        settle_quest_scripts(world, view, quests, shared, settings.processor_count);
    }

    /// Drains session actions queued by script commands since the last call.
    pub fn take_actions(&mut self) -> Vec<ScriptAction> {
        std::mem::take(&mut self.shared.presentation.actions)
    }

    /// Returns the current player profile snapshot.
    #[must_use]
    pub fn profile(&self) -> &PlayerProfile {
        &self.shared.presentation.player
    }

    /// Replaces the player profile before the next script run.
    pub fn set_profile(&mut self, profile: PlayerProfile) {
        self.shared.presentation.player = profile;
    }

    /// Returns the disabled player control categories.
    #[must_use]
    pub const fn player_controls(&self) -> DisabledControls {
        self.shared.presentation.controls
    }

    /// Returns and clears the script-requested player pose replacement.
    pub fn take_player_transform(&mut self) -> Option<openfnv_data::Transform> {
        self.shared.presentation.player_transform.take()
    }

    /// Returns and clears the script-requested player scale replacement.
    pub fn take_player_scale(&mut self) -> Option<f32> {
        self.shared.presentation.player_scale.take()
    }

    /// Returns the active image-space modifier forms in apply order.
    #[must_use]
    pub fn active_image_spaces(&self) -> &[FormId] {
        &self.shared.presentation.image_spaces
    }

    /// Returns how many quest script instances passed the support screen.
    #[cfg(test)]
    pub(crate) fn quest_count(&self) -> usize {
        self.quests.len()
    }

    /// Returns one reference transform override for tests.
    #[cfg(test)]
    pub(crate) fn reference_transform(&self, form: FormId) -> Option<openfnv_data::Transform> {
        self.shared.reference_state.references.get(&form)?.transform
    }

    /// Returns one reference enabled override for tests.
    #[cfg(test)]
    pub(crate) fn reference_enabled_override(&self, form: FormId) -> Option<bool> {
        self.shared.reference_state.references.get(&form)?.enabled
    }

    /// Returns quest processing delay overrides for tests.
    #[cfg(test)]
    pub(crate) fn quest_delay_overrides(&self) -> BTreeMap<FormId, f32> {
        self.shared.quest_state.quest_delays.clone()
    }

    /// Returns how many quest-local snapshots have been published for tests.
    ///
    /// Initial construction publishes each quest once; unchanged runs add none.
    #[cfg(test)]
    pub(crate) fn quest_local_snapshot_updates(&self) -> usize {
        self.shared.global_vars.quest_local_snapshot_updates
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

        for (id, state) in &self.shared.reference_state.references {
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
                transform: state.transform.unwrap_or(reference.data().transform),
                visual: super::ActivatorVisual {
                    model: model.to_string(),
                    scale: state.scale.unwrap_or(reference.data().scale),
                },
            });
        }

        active
    }
}
