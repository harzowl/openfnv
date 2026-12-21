//! Quest state, stage transitions, menu-mode and dialogue script execution.

use openfnv_core::FormId;
use openfnv_data::Script;
use openfnv_world::World;

use super::queue::{references_supported, settle_quest_scripts};
use super::{
    DEFAULT_QUEST_SCRIPT_DELAY, Locals, QuestScript, ScriptRuntime, ScriptView, script_of,
};
use crate::state::{QuestRuntime, QueuedStage};
use crate::vm;

impl QuestScript {
    /// Builds one quest script instance with reset timing, buffers and failure state.
    pub(crate) fn from_parts(
        quest: FormId,
        script: FormId,
        locals: Locals,
        delay: f32,
        own_delay: f32,
        default_delay: f32,
        init_factor: f32,
    ) -> Self {
        Self {
            quest,
            script,
            locals,
            state: super::QuestScriptState {
                delay,
                buffer: 0.0,
                own_delay,
                default_delay,
                init_factor,
                started: false,
                failed: false,
            },
        }
    }
}

impl ScriptRuntime {
    /// Looks up a quest's highest set stage index.
    #[must_use]
    pub fn quest_stage(&self, quest: FormId) -> Option<i32> {
        self.shared
            .quest_state
            .quests
            .get(&quest)
            .map(|state| state.stage)
    }

    /// Returns whether a quest is currently running.
    #[must_use]
    pub fn quest_running(&self, quest: FormId) -> bool {
        self.shared
            .quest_state
            .quests
            .get(&quest)
            .is_some_and(|state| state.running)
    }

    /// Returns whether the HUD automatically shows active quest objectives.
    #[must_use]
    pub const fn auto_display_objectives(&self) -> bool {
        self.shared.quest_state.auto_display_objectives
    }

    /// Returns whether a quest stage has been set.
    #[must_use]
    pub fn stage_done(&self, quest: FormId, stage: u16) -> bool {
        self.shared
            .quest_state
            .quests
            .get(&quest)
            .is_some_and(|state| state.stages_done.contains(&stage))
    }

    /// Returns one objective's displayed flag.
    #[must_use]
    pub fn objective_displayed(&self, quest: FormId, objective: u16) -> bool {
        self.objective_flag(quest, objective, false)
    }

    /// Returns one objective's completed flag.
    #[must_use]
    pub fn objective_completed(&self, quest: FormId, objective: u16) -> bool {
        self.objective_flag(quest, objective, true)
    }

    /// Reads one objective flag, choosing completion over display.
    fn objective_flag(&self, quest: FormId, objective: u16, completed: bool) -> bool {
        self.shared
            .quest_state
            .quests
            .get(&quest)
            .and_then(|state| state.objectives.get(&objective))
            .is_some_and(|objective| {
                if completed {
                    objective.completed
                } else {
                    objective.displayed
                }
            })
    }

    /// Starts one quest by form, creating a script instance when supported.
    pub fn start_quest(&mut self, world: &World, quest: FormId) -> bool {
        let Some(form) = world.form(quest) else {
            return false;
        };
        let Some(data) = world.quest_data(form) else {
            return false;
        };

        let state = self
            .shared
            .quest_state
            .quests
            .entry(quest)
            .or_insert_with(|| QuestRuntime {
                running: true,
                ..QuestRuntime::default()
            });
        state.running = true;

        if let Some(script_id) = data.script
            && !self.quests.iter().any(|instance| instance.quest == quest)
            && let Some(script) = script_of(world, script_id)
            && references_supported(world, script)
        {
            let own_delay = data.script_delay.max(0.0);
            let locals = Locals::from_script(script);
            let instance = QuestScript::from_parts(
                quest,
                script_id,
                locals.clone(),
                0.0,
                own_delay,
                DEFAULT_QUEST_SCRIPT_DELAY,
                1.0,
            );
            self.quests.push(instance);
            self.shared.publish_quest_locals(quest, script_id, &locals);
        }

        true
    }

    /// Sets a quest stage and queues its stage script.
    pub fn set_stage(&mut self, world: &World, quest: FormId, stage: i32) -> bool {
        let Some(form) = world.form(quest) else {
            return false;
        };

        if world.quest_data(form).is_none() {
            return false;
        }

        let Ok(stage_index) = u16::try_from(stage) else {
            return false;
        };

        self.shared.record_stage(quest, stage, stage_index);
        self.shared
            .quest_state
            .queued_stages
            .push_back(QueuedStage {
                quest,
                stage_index: crate::state::QueuedStageIndex { stage: stage_index },
            });

        true
    }

    /// Runs MenuMode blocks matching a menu identifier, such as 1036 for closing RaceSexMenu.
    pub fn run_menu_mode(&mut self, world: &mut World, view: &ScriptView, menu_id: i32) {
        let Self {
            quests,
            shared,
            settings,
            ..
        } = self;

        for quest in quests.iter_mut() {
            if quest.failed {
                continue;
            }

            let Some(script) = script_of(world, quest.script).cloned() else {
                continue;
            };
            let mut host =
                super::opening::runtime_host(world, view, shared, 0.0, settings.processor_count);

            if let Err(error) =
                vm::run_event_block(&script, &mut quest.locals, &mut host, 1, Some(menu_id))
            {
                tracing::warn!(
                    quest = quest.quest.raw(),
                    ?error,
                    "menu mode script stopped"
                );
            }
        }

        settle_quest_scripts(world, view, quests, shared, settings.processor_count);
    }

    /// Runs one attached reference event script block and returns whether it existed.
    pub fn run_reference_event(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        reference: FormId,
        block_id: i16,
    ) -> bool {
        let Some(script_id) = world.reference_script(reference) else {
            return false;
        };
        let Some(script) = script_of(world, script_id).cloned() else {
            return false;
        };

        let mut locals = self.shared.take_reference_locals(reference, &script);
        let mut host = super::opening::runtime_host(
            world,
            view,
            &mut self.shared,
            0.0,
            self.settings.processor_count,
        );

        let found = match vm::run_event_block_owned(
            &script,
            &mut locals,
            &mut host,
            block_id,
            None,
            Some(reference),
        ) {
            Ok(found) => found,
            Err(error) => {
                tracing::warn!(
                    reference = reference.raw(),
                    ?error,
                    "reference event script stopped"
                );

                false
            }
        };

        let dirty = locals.take_dirty();

        if dirty {
            self.shared
                .publish_quest_locals(reference, reference, &locals);
        }

        self.shared
            .global_vars
            .reference_locals
            .insert(reference, locals);

        let Self {
            quests,
            shared,
            settings,
            ..
        } = self;
        settle_quest_scripts(world, view, quests, shared, settings.processor_count);

        found
    }

    /// Runs one embedded dialogue result script with fresh locals.
    pub fn run_result_script(&mut self, world: &mut World, view: &ScriptView, script: &Script) {
        let mut locals = Locals::from_script(script);
        let mut host = super::opening::runtime_host(
            world,
            view,
            &mut self.shared,
            0.0,
            self.settings.processor_count,
        );

        if let Err(error) = vm::run_script(script, &mut locals, &mut host) {
            tracing::warn!(?error, "result script stopped");
        }

        let Self {
            quests,
            shared,
            settings,
            ..
        } = self;
        settle_quest_scripts(world, view, quests, shared, settings.processor_count);
    }

    /// Returns a shared global override when a script wrote the global.
    #[must_use]
    pub fn global_override(&self, form: FormId) -> Option<f32> {
        self.shared.global_vars.globals.get(&form).copied()
    }
}
