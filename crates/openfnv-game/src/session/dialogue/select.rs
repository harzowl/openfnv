//! Dialogue response selection and topic-choice filtering.

use openfnv_core::FormId;

use super::super::Session;
use super::super::conditions::evaluate_conditions;
use super::state::DialogueTopicChoice;
use super::{DialogueLineView, DialogueMode, PLAYER_REFERENCE};

impl Session {
    /// Selects the first eligible response in one or more topics.
    pub(super) fn select_dialogue_info(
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
        let mut guard = super::super::lock_world(&self.world);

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
    pub(super) fn play_dialogue_info(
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
        self.dialogue.close_after_line =
            self.dialogue.mode == DialogueMode::Speech || info.is_goodbye();

        if self.dialogue.player_talk && info.is_goodbye() {
            self.dialogue.mode = DialogueMode::Speech;
        }

        self.dialogue.add_topics = info.add_topics.clone();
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
        self.dialogue.follow_up = if self.dialogue.mode == DialogueMode::Conversation
            && !self.dialogue.close_after_line
        {
            info.follow_up_infos.clone()
        } else {
            Vec::new()
        };
        self.dialogue.follow_topic = Some(topic);
        self.dialogue.next_topics = if self.dialogue.mode == DialogueMode::Conversation
            && !self.dialogue.close_after_line
        {
            info.next_topics.clone()
        } else {
            Vec::new()
        };
        self.script.set_talking(true);

        for script in &info.scripts {
            self.run_result_script(script);
        }
    }

    /// Continues after the active line closes or clears the conversation.
    pub(super) fn continue_dialogue(&mut self) {
        let added = std::mem::take(&mut self.dialogue.add_topics);
        self.dialogue.known_topics.extend(added);

        if let Some(request) = self.dialogue.pending.pop_front() {
            self.start_dialogue_request(request);

            return;
        }

        let Some(speaker) = self.dialogue.speaker else {
            return;
        };
        let target = self.dialogue.target.unwrap_or(PLAYER_REFERENCE);

        if self.dialogue.mode == DialogueMode::Speech || self.dialogue.close_after_line {
            self.close_dialogue();

            return;
        }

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

        self.close_dialogue();
    }

    /// Clears active dialogue fields and marks conversation speech idle.
    fn close_dialogue(&mut self) {
        self.dialogue.speaker = None;
        self.dialogue.target = None;
        self.dialogue.history.clear();
        self.dialogue.topics.clear();
        self.dialogue.follow_up.clear();
        self.dialogue.next_topics.clear();
        self.dialogue.close_after_line = false;
        self.dialogue.player_talk = false;
        self.dialogue.mode = DialogueMode::Speech;
        self.script.set_talking(false);
    }

    /// Selects one eligible INFO from an explicit follow-up info list.
    pub(super) fn select_dialogue_info_forms(
        &mut self,
        infos: &[FormId],
        speaker: FormId,
        target: FormId,
    ) -> Option<FormId> {
        self.pick_dialogue_info(infos.iter().copied(), speaker, target)
    }

    /// Builds selectable topic choices from topic links with at least one eligible response.
    pub(super) fn dialogue_topic_choices(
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
