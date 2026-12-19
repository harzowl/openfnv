//! Speaker names and voice asset path resolution for active dialogue.

use openfnv_core::FormId;
use openfnv_world::World;

use super::{DialogueLineView, DialogueVoiceAsset, PLAYER_REFERENCE, Session};

impl Session {
    /// Returns the speaker display name resolved from the loaded actor record.
    #[must_use]
    pub fn dialogue_speaker_name(&self, line: &DialogueLineView) -> String {
        if line.speaker == PLAYER_REFERENCE {
            return self.character_sheet.name().to_string();
        }

        self.with_world(|world| {
            world
                .reference_actor(line.speaker)
                .or_else(|| world.actor_base_by_form(line.speaker))
                .and_then(|actor| actor.name.clone())
        })
        .unwrap_or_else(|| "Speaker".to_string())
    }

    /// Resolves the active line's voice and lip-sync archive paths.
    ///
    /// Retail voice files follow the published naming convention
    /// `<quest>_<topic prefix>_<response info>_<response number>.ogg` under
    /// the speaker's voice-type folder.
    #[must_use]
    pub fn active_dialogue_voice_asset(&self) -> Option<DialogueVoiceAsset> {
        let line = self.dialogue.active.as_ref()?;
        let response_number = line.current_line()?.response_number.max(1);
        let plugin_index = usize::from(line.info.plugin_id().raw());
        let plugin = self.plugins.get(plugin_index)?;

        self.with_world(|world| {
            let info = world.dialogue_info_by_form(line.info)?;
            let topic_form = info.topic.unwrap_or(line.topic);
            let topic = world.dialogue_topic_by_form(topic_form)?;
            let topic_editor_id = topic.editor_id.as_deref()?;
            let topic_prefix: String = topic_editor_id.chars().take(20).collect();
            let quest = info
                .quests
                .iter()
                .find_map(|quest| quest_editor_id(world, *quest))?;
            let voice_type = self.speaker_voice_type_editor_id(world, line.speaker)?;
            let base = format!(
                "{}_{}_{:08x}_{}.ogg",
                quest.to_ascii_lowercase(),
                topic_prefix.to_ascii_lowercase(),
                line.info.object_id().raw(),
                response_number
            );
            let voice_path = format!(
                r"sound\voice\{}\{}\{}",
                plugin.to_ascii_lowercase(),
                voice_type.to_ascii_lowercase(),
                base
            );
            let lip_path = format!("{}.lip", voice_path.trim_end_matches(".ogg"));

            Some(DialogueVoiceAsset {
                voice_path,
                lip_path,
            })
        })
    }

    /// Resolves the speaker's voice-type editor ID from actor or player data.
    fn speaker_voice_type_editor_id(&self, world: &World, speaker: FormId) -> Option<String> {
        let voice_form = if speaker == PLAYER_REFERENCE {
            let race = world.race_by_form(self.character_sheet.race())?;

            if self.character_sheet.sex().is_female() {
                race.female_voice?
            } else {
                race.male_voice?
            }
        } else {
            world
                .reference_actor(speaker)
                .or_else(|| world.actor_base_by_form(speaker))
                .and_then(|actor| actor.voice_type)?
        };

        world
            .voice_type_by_form(voice_form)
            .and_then(|voice| voice.editor_id.clone())
    }
}

/// Returns one loaded quest's editor ID by resolved form.
fn quest_editor_id(world: &World, quest: FormId) -> Option<String> {
    world.quests().find_map(|(handle, data)| {
        (world.form_data(handle).map(|form| form.id()) == Some(quest))
            .then(|| data.editor_id.clone())
            .flatten()
    })
}
