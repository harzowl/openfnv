//! Quest script instances, scheduling and active activator selection.

use openfnv_core::FormId;
use openfnv_data::{RecordKind, Script, ScriptReference};
use openfnv_world::World;

use super::host::{HostAdapter, PLAYER_REFERENCE, ScriptView, SharedState};
use crate::vm;
use crate::vm::bytecode;
use crate::vm::locals::Locals;

/// Public default for quest scripts without their own `DATA` delay.
///
/// The original reads `fQuestScriptDelayTime` from its INI settings; OpenFNV
/// does not model that setting yet, so the documented five-second default is
/// used.
// TODO(#371): read the documented quest script delay setting once the
// session settings surface includes it.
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

    /// Set after an error so the script is not run again.
    failed: bool,
}

/// Session-owned script locals, timers and dynamic reference state.
pub struct ScriptRuntime {
    /// Enabled start-game-enabled quest scripts in data-handler order.
    quests: Vec<QuestScript>,

    /// Dynamic globals and reference overrides shared by all scripts.
    shared: SharedState,
}

impl ScriptRuntime {
    /// Builds quest script instances from every enabled start-game quest.
    pub fn new(world: &World) -> Self {
        let mut quests = Vec::new();
        let mut skipped = 0usize;

        for (quest_form, quest) in world.quests() {
            if !quest.is_start_game_enabled() {
                continue;
            }

            let Some(script_id) = quest.script else {
                continue;
            };
            let Some(script_form) = world.form(script_id) else {
                continue;
            };
            let Some(script) = world.script_data(script_form) else {
                continue;
            };

            // TODO(#371): run only quest scripts whose commands are
            // implemented; expand the command table and remove this gate as
            // general script coverage lands.
            if !bytecode::script_supported(script) || !references_supported(world, script) {
                skipped += 1;
                continue;
            }

            let Some(quest_id) = world.form_data(quest_form).map(|form| form.id()) else {
                continue;
            };
            let own_delay = quest.script_delay.max(0.0);
            let default_delay = DEFAULT_QUEST_SCRIPT_DELAY;

            // TODO(#371): reproduce the retail initialization stagger for
            // quest scripts without their own DATA delay.
            let delay = if own_delay > 0.0 { 0.0 } else { default_delay };

            quests.push(QuestScript {
                quest: quest_id,
                script: script_id,
                locals: Locals::from_script(script),
                delay,
                buffer: 0.0,
                own_delay,
                default_delay,
                failed: false,
            });
        }

        if skipped > 0 {
            tracing::debug!(skipped, "quest scripts with unimplemented commands");
        }

        Self {
            quests,
            shared: SharedState::default(),
        }
    }

    /// Runs due quest scripts for one frame in quest-list order.
    pub fn update(&mut self, world: &World, delta: f32, view: &ScriptView) {
        let elapsed = delta.max(0.0);
        let Self { quests, shared } = self;

        for quest in quests {
            if quest.failed {
                continue;
            }

            let Some(script) = script_of(world, quest.script) else {
                continue;
            };

            if !delay_elapsed(quest, elapsed) {
                continue;
            }

            let seconds = f64::from(if quest.buffer > 0.0 {
                quest.buffer
            } else {
                elapsed
            });
            let mut host = HostAdapter {
                world,
                view,
                shared,
                seconds_passed: seconds,
            };

            match vm::run_script(script, &mut quest.locals, &mut host) {
                Ok(()) => reload_delay(quest),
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
    }

    /// Returns how many quest script instances passed the support screen.
    #[cfg(test)]
    pub(crate) fn quest_count(&self) -> usize {
        self.quests.len()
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
                model: model.to_string(),
                transform: state.transform.unwrap_or(reference.data().transform),
                scale: reference.data().scale,
            });
        }

        active
    }
}

/// Returns whether direct form references fit the runtime's supported surface.
fn references_supported(world: &World, script: &Script) -> bool {
    script.references.iter().all(|reference| match reference {
        ScriptReference::Variable { .. } => true,
        ScriptReference::Form { form } if *form == PLAYER_REFERENCE => true,
        ScriptReference::Form { form } => world
            .form(*form)
            .and_then(|handle| world.form_data(handle))
            .is_some_and(|data| {
                matches!(
                    data.kind(),
                    RecordKind::Reference
                        | RecordKind::Global
                        | RecordKind::Quest
                        | RecordKind::Script
                )
            }),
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

/// Reloads the delay and clears the seconds buffer after a clean run.
fn reload_delay(quest: &mut QuestScript) {
    let reload = if quest.own_delay > 0.0 {
        quest.own_delay
    } else {
        quest.default_delay
    };

    quest.delay += reload;
    quest.buffer = 0.0;
}
