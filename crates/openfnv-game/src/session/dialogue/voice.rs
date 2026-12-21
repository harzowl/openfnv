//! Speaker names and voice asset path resolution for active dialogue.

use openfnv_core::{FormId, PlanarDirection, Position};
use openfnv_data::Transform;
use openfnv_world::World;

use super::{DialogueCameraView, DialogueLineView, DialogueVoiceAsset, PLAYER_REFERENCE, Session};

/// Provisional speaker head height above the feet in game units.
///
/// TODO(#529): derive the head anchor from the actor skeleton and match the
/// retail dialogue camera distance, side offset and framing from captures.
const DIALOGUE_HEAD_HEIGHT: f32 = 108.0;

/// Provisional camera distance from the speaker along the speaker-to-target line.
const DIALOGUE_CAMERA_DISTANCE: f32 = 155.0;

/// Provisional horizontal camera offset to frame the speaker at three quarters.
const DIALOGUE_CAMERA_SIDE: f32 = 32.0;

/// Provisional camera rise above the speaker head anchor.
const DIALOGUE_CAMERA_RISE: f32 = 12.0;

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
                .and_then(|actor| actor.identity.name.clone())
        })
        .unwrap_or_else(|| "Speaker".to_string())
    }

    /// Returns the dialogue camera shot for the active line.
    ///
    /// The shot frames the speaker from the target-facing side. Returns
    /// `None` when no line is active or the speaker has no world transform.
    #[must_use]
    pub fn dialogue_camera(&self) -> Option<DialogueCameraView> {
        let line = self.dialogue.active.as_ref()?;
        let speaker = self.dialogue_actor_ground(line.speaker)?;
        let target = self.dialogue_actor_ground(line.target)?;
        let forward = horizontal_direction(speaker, target, self.dialogue_facing(line.speaker));
        let head = Position::new(speaker.x, speaker.y, speaker.z + DIALOGUE_HEAD_HEIGHT);
        let side = PlanarDirection::new(-forward.y, forward.x);
        let eye = Position::new(
            head.x + forward.x * DIALOGUE_CAMERA_DISTANCE + side.x * DIALOGUE_CAMERA_SIDE,
            head.y + forward.y * DIALOGUE_CAMERA_DISTANCE + side.y * DIALOGUE_CAMERA_SIDE,
            head.z + DIALOGUE_CAMERA_RISE,
        );
        let target = Position::new(head.x, head.y, head.z - 6.0);

        Some(DialogueCameraView { eye, target })
    }

    /// Returns the feet position of the player or a placed dialogue actor.
    fn dialogue_actor_ground(&self, actor: FormId) -> Option<Position> {
        if actor == PLAYER_REFERENCE {
            let pose = self.pose()?;

            return Some(Position::new(
                pose.transform.position.x,
                pose.transform.position.y,
                pose.transform.position.z - pose.center_height,
            ));
        }

        self.dialogue_reference_transform(actor)
            .map(|transform| transform.position)
    }

    /// Returns the effective transform of a placed dialogue actor.
    fn dialogue_reference_transform(&self, actor: FormId) -> Option<Transform> {
        if let Some(transform) = self.script.reference_transform_override(actor) {
            return Some(transform);
        }

        self.with_world(|world| world.reference_transform(actor))
    }

    /// Returns the horizontal facing vector of a placed dialogue actor.
    fn dialogue_facing(&self, actor: FormId) -> Option<PlanarDirection> {
        let transform = self.dialogue_reference_transform(actor)?;
        let yaw = transform.rotation.yaw;

        Some(PlanarDirection::new(-yaw.sin(), yaw.cos()))
    }

    /// Resolves the active line's voice and lip-sync archive paths.
    ///
    /// Retail voice files follow the published naming convention
    /// `<quest>_<topic prefix>_<response info>_<response number>.ogg` under
    /// the speaker's voice-type folder.
    #[must_use]
    pub fn active_dialogue_voice_asset(&self) -> Option<DialogueVoiceAsset> {
        // TODO(#529): sequence multi-response voice lines and advance on voice
        // completion instead of showing all lines at once.
        let line = self.dialogue.active.as_ref()?;
        let response_number = line
            .lines
            .first()
            .map(|response| response.response_number.max(1))
            .unwrap_or(1);
        let plugin_index = usize::from(line.info.plugin_id().raw());
        let plugin = self.persistence.plugins.get(plugin_index)?;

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
                .and_then(|actor| actor.relations.voice_type)?
        };

        world
            .voice_type_by_form(voice_form)
            .and_then(|voice| voice.editor_id.clone())
    }
}

/// Returns the speaker's horizontal facing vector, falling back to the
/// speaker-to-target direction when the facing is degenerate.
fn horizontal_direction(
    speaker: Position,
    target: Position,
    facing: Option<PlanarDirection>,
) -> PlanarDirection {
    if let Some(facing) = facing {
        let length = (facing.x * facing.x + facing.y * facing.y).sqrt();

        if length > 1e-3 {
            return PlanarDirection::new(facing.x / length, facing.y / length);
        }
    }

    let dx = target.x - speaker.x;
    let dy = target.y - speaker.y;
    let length = (dx * dx + dy * dy).sqrt();

    if length > 1e-3 {
        PlanarDirection::new(dx / length, dy / length)
    } else {
        PlanarDirection::new(0.0, 1.0)
    }
}

/// Returns one loaded quest's editor ID by resolved form.
fn quest_editor_id(world: &World, quest: FormId) -> Option<String> {
    world.quests().find_map(|entry| {
        (world.form_data(entry.handle).map(|form| form.id()) == Some(quest))
            .then(|| entry.quest.editor_id.clone())
            .flatten()
    })
}
