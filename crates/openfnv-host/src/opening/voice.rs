//! Dialogue voice selection and playback for the opening presentation.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_audio::AudioHost;
use openfnv_core::{FormId, Seconds};
use openfnv_game::LipSync;

use crate::{GameAssets, SessionHost};

/// Decoder, active line identity, playback flag and lip sync state.
#[derive(Default)]
pub(crate) struct VoicePlayback {
    /// Decoder and output host, opened when the first voice line plays.
    audio: Option<AudioHost>,

    /// Active dialogue line identity used to suppress restarts.
    line: Option<VoiceLineKey>,

    /// Whether the active line's voice clip was started and has not finished.
    playing: bool,

    /// Decoded facial animation for the active dialogue line.
    lip: Option<LipSync>,
}

/// Opening voice playback resource owned by the host.
#[derive(Resource, Default)]
pub(crate) struct OpeningVoice {
    /// Decoder, active line identity and lip animation state.
    playback: VoicePlayback,

    /// Playback time since the current lip animation started.
    lip_elapsed: Seconds,
}

impl std::ops::Deref for OpeningVoice {
    type Target = VoicePlayback;

    fn deref(&self) -> &Self::Target {
        &self.playback
    }
}

impl std::ops::DerefMut for OpeningVoice {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.playback
    }
}

/// One-based response index in the active response record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VoiceResponseIndex {
    /// One-based ordinal reported by the active response line.
    response: u8,
}

impl From<u8> for VoiceResponseIndex {
    fn from(response: u8) -> Self {
        Self { response }
    }
}

/// Identity of one active dialogue response line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VoiceLineKey {
    /// Reference form whose actor speaks the response.
    speaker: FormId,

    /// Response form whose line is currently active.
    info: FormId,

    /// One-based response index in the active response record.
    response: VoiceResponseIndex,
}

impl std::ops::Deref for VoiceLineKey {
    type Target = VoiceResponseIndex;

    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

impl std::ops::DerefMut for VoiceLineKey {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.response
    }
}

impl OpeningVoice {
    /// Stops the active voice when the displayed dialogue line changes.
    fn sync_line(&mut self, line: Option<VoiceLineKey>, voice: Option<&[u8]>, lip: Option<&[u8]>) {
        if self.line == line {
            return;
        }

        self.line = line;
        self.playing = false;
        self.lip = None;
        self.lip_elapsed = Seconds::ZERO;

        if let Some(audio) = self.audio.as_mut() {
            audio.stop_active();
        }

        self.lip = lip.and_then(decode_lip);

        let Some(bytes) = voice else {
            return;
        };

        let audio = self.audio.get_or_insert_with(open_audio);

        match audio.play_voice_bytes(bytes) {
            Ok(_) => {
                self.playing = true;
                tracing::debug!("started dialogue voice line");
            }
            Err(error) => tracing::warn!(%error, "dialogue voice line could not play"),
        }
    }

    /// Advances the active lip clip and samples its current weights.
    fn advance_lip(&mut self, delta: Seconds) -> Option<openfnv_game::LipWeights> {
        let elapsed = self.lip_elapsed.value() + delta.value().max(0.0);
        self.lip_elapsed = Seconds::new(elapsed);

        let lip = self.lip.as_ref()?;

        Some(lip.weights_at(self.lip_elapsed))
    }

    /// Returns whether the started voice clip has drained from the mixer.
    fn finished(&self) -> bool {
        self.playing
            && self
                .audio
                .as_ref()
                .is_some_and(|audio| audio.active_voices() == 0)
    }
}

/// Decodes lip bytes, reporting malformed assets without stopping subtitles.
fn decode_lip(bytes: &[u8]) -> Option<LipSync> {
    match LipSync::decode(bytes) {
        Ok(lip) => Some(lip),
        Err(error) => {
            tracing::warn!(%error, "dialogue lip animation could not decode");

            None
        }
    }
}

/// Opens the native output or falls back to the null sink.
fn open_audio() -> AudioHost {
    match AudioHost::open() {
        Ok(host) => host,
        Err(error) => {
            tracing::warn!(%error, "audio output unavailable; using null sink");

            AudioHost::null()
        }
    }
}

/// Encoded voice and lip bytes for one active line.
struct LineAssetBytes {
    /// Ogg Vorbis voice clip bytes.
    voice: Option<Arc<[u8]>>,

    /// Companion lip-sync bytes.
    lip: Option<Arc<[u8]>>,
}

/// Reads the active line's voice and lip bytes when its identity changes.
fn read_line_assets(
    session: &openfnv_game::Session,
    assets: Option<&GameAssets>,
) -> LineAssetBytes {
    let Some(asset) = session.active_dialogue_voice_asset() else {
        return LineAssetBytes {
            voice: None,
            lip: None,
        };
    };
    let Some(assets) = assets else {
        return LineAssetBytes {
            voice: None,
            lip: None,
        };
    };
    let source = assets.source_handle();
    let voice = source.read_archive_path(&asset.voice_path);
    let lip = source.read_archive_path(&asset.lip_path);

    if voice.is_none() {
        tracing::warn!(path = %asset.voice_path, "dialogue voice asset missing");
    }

    if lip.is_none() {
        tracing::debug!(path = %asset.lip_path, "dialogue lip asset missing");
    }

    LineAssetBytes { voice, lip }
}

/// Completes a single-response line when its voice clip drains.
fn finish_drained_line(
    session: &mut openfnv_game::Session,
    voice: &mut OpeningVoice,
    focus: Option<&mut super::OpeningFocus>,
) -> bool {
    if !voice.finished()
        || !session
            .active_dialogue_line()
            .is_some_and(|line| line.lines.len() == 1)
    {
        return false;
    }

    voice.playing = false;
    session.advance_dialogue();

    if let Some(focus) = focus {
        focus.selected = 0;
    }

    true
}

/// Builds the active line's identity key.
fn line_key(session: &openfnv_game::Session) -> Option<VoiceLineKey> {
    let line = session.active_dialogue_line()?;

    Some(VoiceLineKey {
        speaker: line.speaker,
        info: line.info,
        response: line
            .lines
            .first()
            .map_or(1, |response| response.response_number)
            .into(),
    })
}

/// Clears the rendered speaking face when no dialogue line is active.
fn clear_face(face: Option<&mut openfnv_render::SpeechFace>) {
    if let Some(face) = face {
        face.speaker = None;
        face.mouth_open = 0.0;
    }
}

/// Publishes sampled lip weights to the rendered speaking face.
fn publish_face(
    face: Option<&mut openfnv_render::SpeechFace>,
    key: VoiceLineKey,
    weights: Option<openfnv_game::LipWeights>,
) {
    if let Some(face) = face {
        face.speaker = Some(key.speaker);
        face.mouth_open = weights.map_or(0.0, |weights| weights.jaw_open());
    }
}

/// Starts or stops dialogue voice playback when the active line changes.
pub(crate) fn update(
    mut host: Option<ResMut<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    time: Option<Res<Time>>,
    mut voice: ResMut<OpeningVoice>,
    mut focus: Option<ResMut<super::OpeningFocus>>,
    speech: Option<ResMut<openfnv_render::SpeechFace>>,
) {
    let Some(host) = host.as_deref_mut() else {
        return;
    };
    let mut speech = speech;
    let mut face = speech.as_deref_mut();
    let Some(session) = host.session.as_mut() else {
        voice.sync_line(None, None, None);
        clear_face(face.as_deref_mut());

        return;
    };

    if finish_drained_line(session, &mut voice, focus.as_deref_mut()) {
        return;
    }

    let Some(key) = line_key(session) else {
        voice.sync_line(None, None, None);
        clear_face(face.as_deref_mut());

        return;
    };

    if voice.line != Some(key) {
        let bytes = read_line_assets(session, assets.as_deref());

        voice.sync_line(Some(key), bytes.voice.as_deref(), bytes.lip.as_deref());
        publish_face(face.as_deref_mut(), key, None);
    }

    let delta = Seconds::new(time.as_deref().map_or(0.0, |time| time.delta_secs()));

    if let Some(weights) = voice.advance_lip(delta) {
        tracing::trace!(
            phonemes = ?weights.phonemes(),
            modifiers = ?weights.modifiers(),
            "dialogue lip weights"
        );
        publish_face(face, key, Some(weights));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_face_tracks_speaker_and_clears_when_dialogue_ends() {
        let key = VoiceLineKey {
            speaker: FormId::from_raw(0x100),
            info: FormId::from_raw(0x200),
            response: 1.into(),
        };
        let mut face = openfnv_render::SpeechFace::default();

        publish_face(Some(&mut face), key, None);
        assert_eq!(face.speaker, Some(FormId::from_raw(0x100)));
        assert_eq!(face.mouth_open, 0.0);

        clear_face(Some(&mut face));
        assert_eq!(face.speaker, None);
        assert_eq!(face.mouth_open, 0.0);
    }
}
