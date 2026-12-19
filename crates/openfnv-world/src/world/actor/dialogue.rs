//! Dialogue topics, responses and message box components stored on the world.

use std::collections::HashMap;

use openfnv_core::FormId;
use openfnv_data::{DialogueInfo, DialogueTopic, Message, RecordKind};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

/// Dialogue and message component tables keyed by form or editor ID.
#[derive(Default)]
pub(crate) struct DialogueComponents {
    /// Topic components keyed by form.
    pub(crate) dialogue_topics: HashMap<FormHandle, DialogueTopic>,

    /// Dialogue topics indexed by case-sensitive editor ID.
    pub(crate) dialogue_topics_by_editor_id: HashMap<String, FormHandle>,

    /// Response components keyed by form.
    pub(crate) dialogue_infos: HashMap<FormHandle, DialogueInfo>,

    /// Topic child response forms in load order.
    pub(crate) dialogue_topic_infos: HashMap<FormHandle, Vec<FormHandle>>,

    /// Message box components keyed by form.
    pub(crate) messages: HashMap<FormHandle, Message>,

    /// Message boxes indexed by case-sensitive editor ID.
    pub(crate) messages_by_editor_id: HashMap<String, FormHandle>,
}

impl World {
    /// Stores one decoded `DIAL` topic.
    pub fn set_dialogue_topic(&mut self, form: FormHandle, value: DialogueTopic) -> Result<()> {
        self.require_kind(form, RecordKind::Dialogue)?;

        if let Some(editor_id) = value.editor_id.clone() {
            self.dialogue
                .dialogue_topics_by_editor_id
                .insert(editor_id, form);
        }

        self.dialogue.dialogue_topics.insert(form, value);

        Ok(())
    }

    /// Returns one dialogue topic by form handle.
    #[must_use]
    pub fn dialogue_topic_data(&self, form: FormHandle) -> Option<&DialogueTopic> {
        self.dialogue.dialogue_topics.get(&form)
    }

    /// Returns one dialogue topic by resolved form ID.
    #[must_use]
    pub fn dialogue_topic_by_form(&self, form: FormId) -> Option<&DialogueTopic> {
        self.form(form)
            .and_then(|handle| self.dialogue_topic_data(handle))
    }

    /// Returns the form of one dialogue topic by editor ID.
    #[must_use]
    pub fn dialogue_topic_form_by_editor_id(&self, editor_id: &str) -> Option<FormId> {
        let handle = *self.dialogue.dialogue_topics_by_editor_id.get(editor_id)?;

        self.form_data(handle).map(|form| form.id())
    }

    /// Stores one decoded `INFO` response and links it under its topic.
    pub fn set_dialogue_info(&mut self, form: FormHandle, value: DialogueInfo) -> Result<()> {
        self.require_kind(form, RecordKind::DialogueInfo)?;

        if let Some(topic) = value.topic
            && let Some(topic_handle) = self.form(topic)
        {
            let children = self
                .dialogue
                .dialogue_topic_infos
                .entry(topic_handle)
                .or_default();

            if !children.contains(&form) {
                children.push(form);
            }
        }

        self.dialogue.dialogue_infos.insert(form, value);

        Ok(())
    }

    /// Returns one dialogue response by resolved form ID.
    #[must_use]
    pub fn dialogue_info_by_form(&self, form: FormId) -> Option<&DialogueInfo> {
        let handle = self.form(form)?;

        self.dialogue.dialogue_infos.get(&handle)
    }

    /// Returns the response forms belonging to one topic in file order.
    #[must_use]
    pub fn dialogue_topic_infos(&self, topic: FormId) -> Vec<FormId> {
        let Some(topic_handle) = self.form(topic) else {
            return Vec::new();
        };

        self.dialogue
            .dialogue_topic_infos
            .get(&topic_handle)
            .map(|forms| {
                forms
                    .iter()
                    .filter_map(|handle| self.form_data(*handle).map(|form| form.id()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Returns response forms ordered by the topic's `QSTI` quest order.
    ///
    /// Within one quest group the original record order is preserved.
    #[must_use]
    pub fn dialogue_topic_infos_ordered(&self, topic: FormId) -> Vec<FormId> {
        let Some(topic_data) = self.dialogue_topic_by_form(topic) else {
            return Vec::new();
        };
        let quest_order = topic_data.quests.clone();
        let mut infos = self.dialogue_topic_infos(topic);
        infos.sort_by_key(|info| {
            self.dialogue_info_by_form(*info)
                .map(|data| {
                    data.quests
                        .iter()
                        .filter_map(|quest| quest_order.iter().position(|entry| entry == quest))
                        .min()
                        .unwrap_or(usize::MAX)
                })
                .unwrap_or(usize::MAX)
        });

        infos
    }

    /// Stores one decoded `MESG` message box.
    pub fn set_message(&mut self, form: FormHandle, value: Message) -> Result<()> {
        self.require_kind(form, RecordKind::Message)?;

        if let Some(editor_id) = value.editor_id.clone() {
            self.dialogue.messages_by_editor_id.insert(editor_id, form);
        }

        self.dialogue.messages.insert(form, value);

        Ok(())
    }

    /// Returns one message box by resolved form ID.
    #[must_use]
    pub fn message_by_form(&self, form: FormId) -> Option<&Message> {
        let handle = self.form(form)?;

        self.dialogue.messages.get(&handle)
    }

    /// Returns one message box by editor ID.
    #[must_use]
    pub fn message_by_editor_id(&self, editor_id: &str) -> Option<&Message> {
        let handle = *self.dialogue.messages_by_editor_id.get(editor_id)?;

        self.dialogue.messages.get(&handle)
    }

    /// Returns the form ID of one message box by editor ID.
    #[must_use]
    pub fn message_form_by_editor_id(&self, editor_id: &str) -> Option<FormId> {
        let handle = *self.dialogue.messages_by_editor_id.get(editor_id)?;

        self.form_data(handle).map(|form| form.id())
    }
}
