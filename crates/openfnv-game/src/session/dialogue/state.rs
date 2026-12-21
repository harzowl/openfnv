//! Dialogue view, menu-choice and request records shared by runtime and UI.

use std::collections::{BTreeSet, VecDeque};
use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, Position};
use openfnv_data::DialogueResponseLine;

/// Spoken response text and its per-line metadata.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogueLineContent {
    /// Combined spoken text of every response line.
    pub text: String,

    /// Individual response lines with emotion and sound metadata.
    pub lines: Vec<DialogueResponseLine>,
}

/// One active spoken response line presented by the dialogue UI.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogueLineView {
    /// Reference form whose actor speaks this line.
    pub speaker: FormId,

    /// Listening reference form receiving the line.
    pub target: FormId,

    /// Topic currently playing.
    pub topic: FormId,

    /// Dialogue response record that produced the active line.
    pub info: FormId,

    /// Spoken text and per-line metadata.
    pub content: DialogueLineContent,

    /// Voice sound form from the first matching response line.
    pub sound: Option<FormId>,
}

impl Deref for DialogueLineView {
    type Target = DialogueLineContent;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl DerefMut for DialogueLineView {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.content
    }
}

/// Camera eye and look target for the active dialogue shot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogueCameraView {
    /// World-space camera eye.
    pub eye: Position,

    /// World-space point the camera looks at.
    pub target: Position,
}

/// Archive paths for the active dialogue line's voice and lip assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueVoiceAsset {
    /// Archive path of the Ogg Vorbis voice clip.
    pub voice_path: String,

    /// Archive path of the companion `.lip` animation.
    pub lip_path: String,
}

/// Player-facing label of one dialogue topic choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogueTopicLabel {
    /// Player-facing topic line from `FULL`.
    pub text: String,
}

/// One selectable topic in the dialogue menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueTopicChoice {
    /// Topic form to play when chosen.
    pub topic: FormId,

    /// Player-facing topic line.
    pub label: DialogueTopicLabel,
}

impl Deref for DialogueTopicChoice {
    type Target = DialogueTopicLabel;

    fn deref(&self) -> &Self::Target {
        &self.label
    }
}

impl DerefMut for DialogueTopicChoice {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.label
    }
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
}
