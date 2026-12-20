//! Dialogue view, menu-choice and request records shared by runtime and UI.

use std::collections::{BTreeSet, VecDeque};

use openfnv_core::{FormId, Position};
use openfnv_data::DialogueResponseLine;

/// One active spoken response line presented by the dialogue UI.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogueLineView {
    /// Reference form whose actor speaks this line.
    pub speaker: FormId,

    /// Listening reference form receiving the line.
    pub target: FormId,

    /// Topic currently playing.
    pub topic: FormId,

    /// Response info form.
    pub info: FormId,

    /// Spoken text of the active response line.
    pub text: String,

    /// Individual response lines with emotion and sound metadata.
    pub lines: Vec<DialogueResponseLine>,

    /// Voice sound form from the active response line.
    pub sound: Option<FormId>,

    /// Zero-based index of the response line currently displayed.
    pub response_index: usize,
}

impl DialogueLineView {
    /// Returns the response line selected by `response_index`.
    #[must_use]
    pub fn current_line(&self) -> Option<&DialogueResponseLine> {
        self.lines.get(self.response_index)
    }

    /// Returns the trimmed text of the active response line.
    #[must_use]
    pub fn current_text(&self) -> &str {
        self.current_line().map_or("", |line| line.text.trim())
    }

    /// Advances to the next response line and returns whether one existed.
    pub fn advance_response(&mut self) -> bool {
        let next = self.response_index + 1;

        let Some(line) = self.lines.get(next) else {
            return false;
        };

        self.response_index = next;
        self.text = line.text.trim().to_string();
        self.sound = line.sound;

        true
    }
}

/// Camera eye, look target and field of view for the active dialogue shot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogueCameraView {
    /// World-space camera eye.
    pub eye: Position,

    /// World-space point the camera looks at.
    pub target: Position,

    /// Horizontal field of view in degrees after dialogue zoom.
    pub fov_degrees: f32,
}

/// Speaker head bounding sphere used by the retail focus camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogueFocusTarget {
    /// Reference form whose head is framed.
    pub speaker: FormId,

    /// World-space head bound centre.
    pub center: Position,

    /// World-space head bound radius.
    pub radius: f32,
}

/// Archive paths for the active dialogue line's voice and lip assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueVoiceAsset {
    /// Archive path of the Ogg Vorbis voice clip.
    pub voice_path: String,

    /// Archive path of the companion `.lip` animation.
    pub lip_path: String,
}

/// One selectable topic in the dialogue menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueTopicChoice {
    /// Topic form to play when chosen.
    pub topic: FormId,

    /// Player-facing topic line from `FULL`.
    pub text: String,
}

/// Whether the active dialogue request may offer a topic menu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum DialogueMode {
    /// World speech from `SayTo`; never opens the dialogue menu.
    #[default]
    Speech,

    /// Interactive conversation that may offer topics.
    Conversation,
}

/// Queued topic request from a script or package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PendingDialogue {
    /// `SayTo` a topic from a speaker to a target.
    SayTo {
        /// Reference form initiating the spoken topic.
        speaker: FormId,

        /// Listener form receiving the spoken topic.
        target: FormId,

        /// Conversation topic form spoken by the speaker.
        topic: FormId,
    },

    /// `StartConversation` with an actor.
    StartConversation {
        /// Reference form starting the conversation.
        speaker: FormId,

        /// Optional listener reference when the conversation starts.
        target: Option<FormId>,

        /// Optional topic; `None` starts with the greeting topic.
        topic: Option<FormId>,
    },

    /// Player-initiated talk with an actor.
    Talk {
        /// Actor the player is talking to.
        speaker: FormId,
    },
}

/// Dialogue runtime state shared by session scripts and host UI.
#[derive(Debug, Default)]
pub(crate) struct DialogueState {
    /// Current active response line, if any.
    pub(crate) active: Option<DialogueLineView>,

    /// Topic choices shown after the active response ends.
    pub(crate) topics: Vec<DialogueTopicChoice>,

    /// Reference currently speaking, when a conversation is active.
    pub(crate) speaker: Option<FormId>,

    /// Current listening target reference.
    pub(crate) target: Option<FormId>,

    /// Responses already played in the current conversation.
    pub(crate) history: Vec<FormId>,

    /// Responses marked say-once that have already played.
    pub(crate) said_once: BTreeSet<FormId>,

    /// Requests raised while another response line is active.
    pub(crate) pending: VecDeque<PendingDialogue>,

    /// Follow-up infos attached to the current response.
    pub(crate) follow_up: Vec<FormId>,

    /// Topic owning the follow-up infos.
    pub(crate) follow_topic: Option<FormId>,

    /// Topic choices attached to the current response.
    pub(crate) next_topics: Vec<FormId>,

    /// Whether the current request is world speech or interactive conversation.
    pub(crate) mode: DialogueMode,

    /// Whether the current greeting started from player-initiated talk.
    pub(crate) player_talk: bool,

    /// Whether the active response ends the conversation after its lines.
    pub(crate) close_after_line: bool,

    /// Known topics added by the player or completed responses.
    pub(crate) known_topics: BTreeSet<FormId>,

    /// Topics added by the active response, applied when it ends.
    pub(crate) add_topics: Vec<FormId>,

    /// Speaker head target supplied by the asset host.
    pub(crate) focus_target: Option<DialogueFocusTarget>,

    /// Retail dialogue focus camera zoom and turn state.
    pub(crate) focus: super::focus::DialogueFocusState,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, response_number: u8, sound: Option<FormId>) -> DialogueResponseLine {
        DialogueResponseLine {
            text: text.to_string(),
            emotion_type: 0,
            emotion_value: 0,
            response_number,
            response_flags: 0,
            sound,
        }
    }

    #[test]
    fn advances_response_lines_and_updates_text_and_sound() {
        let first = FormId::from_raw(0x100);
        let second = FormId::from_raw(0x200);
        let mut view = DialogueLineView {
            speaker: FormId::from_raw(1),
            target: FormId::from_raw(2),
            topic: FormId::from_raw(3),
            info: FormId::from_raw(4),
            text: " First ".trim().to_string(),
            lines: vec![
                line(" First ", 1, Some(first)),
                line("Second", 2, Some(second)),
            ],
            sound: Some(first),
            response_index: 0,
        };

        assert_eq!(view.current_text(), "First");
        assert!(view.advance_response());
        assert_eq!(view.response_index, 1);
        assert_eq!(view.text, "Second");
        assert_eq!(view.sound, Some(second));
        assert!(!view.advance_response());
        assert_eq!(view.current_text(), "Second");
    }
}
