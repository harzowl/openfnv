//! Dialogue selection, topic links and subtitle/voice state for the opening scene.

mod focus;
mod lip;
mod state;
mod voice;

use openfnv_core::FormId;
use openfnv_obscript::ScriptAction;

use super::Session;
use super::conditions::evaluate_conditions;

pub use lip::{LipError, LipSync, LipWeights, PhonemeChannel};
pub(crate) use state::DialogueState;
pub(crate) use state::PendingDialogue;
pub use state::{
    DialogueCameraView, DialogueFocusTarget, DialogueLineView, DialogueTopicChoice,
    DialogueVoiceAsset,
};

/// Player reference form used in script dialogue commands.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

impl Session {
    /// Returns the active dialogue line for subtitle and voice UI.
    #[must_use]
    pub fn active_dialogue_line(&self) -> Option<&DialogueLineView> {
        self.dialogue.active.as_ref()
    }

    /// Returns the reference whose head the dialogue focus camera frames.
    #[must_use]
    pub fn dialogue_focus_speaker(&self) -> Option<FormId> {
        if let Some(line) = self.dialogue.active.as_ref() {
            return Some(line.speaker);
        }

        if !self.dialogue.topics.is_empty() {
            return self.dialogue.speaker;
        }

        None
    }

    /// Publishes the speaker head bound computed by the asset host.
    pub fn set_dialogue_focus_target(&mut self, target: Option<DialogueFocusTarget>) {
        let changed_speaker = self.dialogue.focus_target.map(|current| current.speaker)
            != target.map(|next| next.speaker);

        if changed_speaker {
            self.dialogue.focus.reset();
        }

        self.dialogue.focus_target = target;
    }

    /// Advances the active info record to its next response line.
    ///
    /// Returns `false` when the active response already shows its last line.
    pub fn advance_dialogue_response(&mut self) -> bool {
        let Some(line) = self.dialogue.active.as_mut() else {
            return false;
        };

        line.advance_response()
    }

    /// Returns the selectable dialogue topics currently offered.
    #[must_use]
    pub fn dialogue_topics(&self) -> &[DialogueTopicChoice] {
        &self.dialogue.topics
    }

    /// Returns whether dialogue UI is waiting for a topic choice.
    #[must_use]
    pub fn dialogue_menu_open(&self) -> bool {
        self.dialogue.active.is_none() && !self.dialogue.topics.is_empty()
    }

    /// Advances the active dialogue line and starts the next follow-up or menu.
    pub fn advance_dialogue(&mut self) -> bool {
        if self.dialogue.active.is_none() {
            return false;
        }

        self.dialogue.active = None;
        self.continue_dialogue();
        self.drain_script_actions();

        true
    }

    /// Chooses one offered dialogue topic by its index in [`Self::dialogue_topics`].
    pub fn choose_dialogue_topic(&mut self, index: usize) -> bool {
        let Some(choice) = self.dialogue.topics.get(index).cloned() else {
            return false;
        };
        let Some(speaker) = self.dialogue.speaker else {
            return false;
        };
        let target = self.dialogue.target.unwrap_or(PLAYER_REFERENCE);

        self.dialogue.topics.clear();

        let Some(info) = self.select_dialogue_info(&[choice.topic], speaker, target) else {
            return false;
        };

        self.play_dialogue_info(choice.topic, info, speaker, target);
        self.drain_script_actions();

        true
    }

    /// Starts a conversation with the nearest scripted speaker or the supplied one.
    pub fn start_conversation_with(
        &mut self,
        speaker: FormId,
        target: FormId,
        topic: Option<FormId>,
    ) {
        self.enqueue_dialogue_request(PendingDialogue::StartConversation {
            speaker,
            target: Some(target),
            topic,
        });
        self.drain_script_actions();
    }

    /// Handles one dialogue script action.
    pub(crate) fn handle_dialogue_action(&mut self, action: &ScriptAction) {
        let request = match action {
            ScriptAction::SayTo {
                speaker,
                target,
                topic,
            } => Some(PendingDialogue::SayTo {
                speaker: *speaker,
                target: *target,
                topic: *topic,
            }),
            ScriptAction::StartConversation {
                speaker,
                target,
                topic,
            } => Some(PendingDialogue::StartConversation {
                speaker: *speaker,
                target: *target,
                topic: *topic,
            }),
            _ => None,
        };

        if let Some(request) = request {
            self.enqueue_dialogue_request(request);
        }
    }

    /// Queues a dialogue request or starts it when no line or menu is active.
    pub(crate) fn enqueue_dialogue_request(&mut self, request: PendingDialogue) {
        if self.dialogue.active.is_some() {
            self.dialogue.pending.push_back(request);

            return;
        }

        self.start_dialogue_request(request);
    }

    /// Starts one queued dialogue request immediately.
    fn start_dialogue_request(&mut self, request: PendingDialogue) {
        let (speaker, target, topic) = match request {
            PendingDialogue::SayTo {
                speaker,
                target,
                topic,
            } => (speaker, target, Some(topic)),
            PendingDialogue::StartConversation {
                speaker,
                target,
                topic,
            } => (speaker, target.unwrap_or(PLAYER_REFERENCE), topic),
        };

        let new_conversation = self.dialogue.speaker != Some(speaker)
            || self.dialogue.target != Some(target)
            || (self.dialogue.active.is_none() && self.dialogue.topics.is_empty());

        if new_conversation {
            self.dialogue.history.clear();
            self.dialogue.pending.clear();
        }

        self.dialogue.speaker = Some(speaker);
        self.dialogue.target = Some(target);
        self.dialogue.topics.clear();

        let topic = topic.or_else(|| self.greeting_topic());
        let Some(topic) = topic else {
            return;
        };

        if let Some(info) = self.select_dialogue_info(&[topic], speaker, target) {
            self.play_dialogue_info(topic, info, speaker, target);
        }
    }

    /// Returns the shared `GREETING` topic when loaded.
    fn greeting_topic(&self) -> Option<FormId> {
        self.with_world(|world| world.dialogue_topic_form_by_editor_id("GREETING"))
    }

    /// Selects the first eligible response in one or more topics.
    fn select_dialogue_info(
        &mut self,
        topics: &[FormId],
        speaker: FormId,
        target: FormId,
    ) -> Option<FormId> {
        let candidates = self.with_world(|world| {
            let mut infos = Vec::new();

            for topic in topics {
                infos.extend(world.dialogue_topic_infos_ordered(*topic).iter().copied());
            }

            infos
        });

        self.pick_dialogue_info(candidates.into_iter(), speaker, target)
    }

    /// Selects the first eligible response from ordered candidate info forms.
    fn pick_dialogue_info(
        &mut self,
        candidates: impl Iterator<Item = FormId>,
        speaker: FormId,
        target: FormId,
    ) -> Option<FormId> {
        let history = self.dialogue.history.clone();
        let said_once = self.dialogue.said_once.clone();
        let view = self.script_view()?;
        let mut guard = super::lock_world(&self.world);

        for info_id in candidates {
            if history.contains(&info_id) {
                continue;
            }

            let Some(info) = guard.dialogue_info_by_form(info_id).cloned() else {
                continue;
            };
            let quest_blocked = !info.quests.is_empty()
                && !info
                    .quests
                    .iter()
                    .any(|quest| self.script.quest_running(*quest));

            if quest_blocked || (info.is_say_once() && said_once.contains(&info_id)) {
                continue;
            }

            if evaluate_conditions(
                &mut self.script,
                &mut guard,
                &view,
                &info.conditions,
                speaker,
                target,
            ) {
                return Some(info_id);
            }
        }

        None
    }

    /// Plays one selected response and runs its result script.
    fn play_dialogue_info(
        &mut self,
        topic: FormId,
        info_id: FormId,
        speaker: FormId,
        target: FormId,
    ) {
        let Some(info) = self.with_world(|world| world.dialogue_info_by_form(info_id).cloned())
        else {
            return;
        };
        let first_line = info.lines.first();
        let text = first_line
            .map(|line| line.text.trim().to_string())
            .unwrap_or_default();
        let sound = first_line.and_then(|line| line.sound);

        if info.is_say_once() {
            self.dialogue.said_once.insert(info_id);
        }

        self.dialogue.history.push(info_id);
        self.dialogue.topics.clear();
        self.dialogue.active = Some(DialogueLineView {
            speaker,
            target,
            topic,
            info: info_id,
            text,
            lines: info.lines.clone(),
            sound,
            response_index: 0,
        });
        self.dialogue.follow_up = info.follow_up_infos.clone();
        self.dialogue.follow_topic = Some(topic);
        self.dialogue.next_topics = info.next_topics.clone();
        self.script.set_talking(true);

        for script in &info.scripts {
            self.run_result_script(script);
        }
    }

    /// Continues after the active line closes or clears the conversation.
    fn continue_dialogue(&mut self) {
        if let Some(request) = self.dialogue.pending.pop_front() {
            self.start_dialogue_request(request);

            return;
        }

        let Some(speaker) = self.dialogue.speaker else {
            return;
        };
        let target = self.dialogue.target.unwrap_or(PLAYER_REFERENCE);

        if !self.dialogue.follow_up.is_empty() {
            let follow_topic = self.dialogue.follow_topic;
            let infos = std::mem::take(&mut self.dialogue.follow_up);

            if let Some(info) = self.select_dialogue_info_forms(&infos, speaker, target) {
                let topic = self
                    .with_world(|world| {
                        world
                            .dialogue_info_by_form(info)
                            .and_then(|data| data.topic)
                    })
                    .or(follow_topic)
                    .unwrap_or(FormId::from_raw(0));
                self.play_dialogue_info(topic, info, speaker, target);

                return;
            }
        }

        if !self.dialogue.next_topics.is_empty() {
            let topics = std::mem::take(&mut self.dialogue.next_topics);
            let choices = self.dialogue_topic_choices(&topics, speaker, target);

            if !choices.is_empty() {
                self.dialogue.topics = choices;

                return;
            }
        }

        self.dialogue.speaker = None;
        self.dialogue.target = None;
        self.dialogue.history.clear();
        self.script.set_talking(false);
    }

    /// Selects one eligible INFO from an explicit follow-up info list.
    fn select_dialogue_info_forms(
        &mut self,
        infos: &[FormId],
        speaker: FormId,
        target: FormId,
    ) -> Option<FormId> {
        self.pick_dialogue_info(infos.iter().copied(), speaker, target)
    }

    /// Builds selectable topic choices from topic links with at least one eligible response.
    fn dialogue_topic_choices(
        &mut self,
        topics: &[FormId],
        speaker: FormId,
        target: FormId,
    ) -> Vec<DialogueTopicChoice> {
        let mut choices = Vec::new();

        for topic in topics {
            let Some(topic_data) =
                self.with_world(|world| world.dialogue_topic_by_form(*topic).cloned())
            else {
                continue;
            };

            if self
                .select_dialogue_info(&[*topic], speaker, target)
                .is_none()
            {
                continue;
            }

            let text = topic_data
                .name
                .clone()
                .or(topic_data.editor_id.clone())
                .unwrap_or_default();
            choices.push(DialogueTopicChoice {
                topic: *topic,
                text,
            });
        }

        choices
    }
}
