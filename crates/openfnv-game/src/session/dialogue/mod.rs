//! Dialogue selection, topic links and subtitle/voice state for the opening scene.

mod focus;
mod lip;
mod select;
mod state;
mod voice;

use openfnv_core::FormId;
use openfnv_obscript::ScriptAction;

use super::Session;

pub use lip::{LipError, LipSync, LipWeights, PhonemeChannel};
pub(crate) use state::DialogueMode;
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
    ///
    /// Only player-initiated conversations open the dialogue menu that drives
    /// the focus camera; scripted speech keeps the player's view unchanged and
    /// the camera always frames the conversation partner.
    #[must_use]
    pub fn dialogue_focus_speaker(&self) -> Option<FormId> {
        if !self.dialogue.player_talk {
            return None;
        }

        if self.dialogue.active.is_none() && self.dialogue.topics.is_empty() {
            return None;
        }

        self.dialogue.speaker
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
        self.dialogue.mode == DialogueMode::Conversation
            && self.dialogue.active.is_none()
            && !self.dialogue.topics.is_empty()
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

    /// Talks to an actor as the player.
    pub fn talk_to(&mut self, speaker: FormId) {
        self.enqueue_dialogue_request(PendingDialogue::Talk { speaker });
        self.drain_script_actions();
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
        let (speaker, target, topic, mode, player_talk) = match request {
            PendingDialogue::SayTo {
                speaker,
                target,
                topic,
            } => (speaker, target, Some(topic), DialogueMode::Speech, false),
            PendingDialogue::StartConversation {
                speaker,
                target,
                topic,
            } if speaker == PLAYER_REFERENCE => {
                let Some(npc) = target else {
                    return;
                };

                (
                    npc,
                    PLAYER_REFERENCE,
                    topic,
                    DialogueMode::Conversation,
                    true,
                )
            }
            PendingDialogue::StartConversation {
                speaker,
                target,
                topic,
            } => (
                speaker,
                target.unwrap_or(PLAYER_REFERENCE),
                topic,
                DialogueMode::Conversation,
                false,
            ),
            PendingDialogue::Talk { speaker } => (
                speaker,
                PLAYER_REFERENCE,
                None,
                DialogueMode::Conversation,
                true,
            ),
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
        self.dialogue.mode = mode;
        self.dialogue.player_talk = player_talk;
        self.dialogue.close_after_line = false;
        self.dialogue.topics.clear();
        self.dialogue.add_topics.clear();
        self.dialogue.follow_up.clear();
        self.dialogue.next_topics.clear();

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
}
