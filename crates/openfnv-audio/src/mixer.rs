//! Deterministic PCM mixer for dialogue and general sound playback.

use openfnv_formats_audio::{AudioFormat, PcmBuffer};

/// One voice category controlled by the mixer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundCategory {
    /// Master gain category.
    Master,

    /// Footstep category.
    Footsteps,

    /// Spoken dialogue and voice category.
    Voice,

    /// Effects category.
    Effects,

    /// Music category.
    Music,

    /// Radio category.
    Radio,
}

impl SoundCategory {
    /// Categories in mixer order.
    pub const ALL: [Self; 6] = [
        Self::Master,
        Self::Footsteps,
        Self::Voice,
        Self::Effects,
        Self::Music,
        Self::Radio,
    ];

    /// Returns the category's slot in the gain table.
    const fn index(self) -> usize {
        match self {
            Self::Master => 0,
            Self::Footsteps => 1,
            Self::Voice => 2,
            Self::Effects => 3,
            Self::Music => 4,
            Self::Radio => 5,
        }
    }
}

/// Identifier of one scheduled mixer voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceId {
    /// Monotonic voice value.
    value: u64,
}

/// One category's base gain and secondary gain.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CategoryGain {
    /// User-facing base gain.
    base: f32,

    /// Secondary gain applied on top of the base gain.
    secondary: f32,
}

impl Default for CategoryGain {
    fn default() -> Self {
        // TODO(#418): replace unity defaults with retail category defaults and
        // confirm mixed gains against the retail capture matrix.
        Self {
            base: 1.0,
            secondary: 1.0,
        }
    }
}

impl CategoryGain {
    /// Combined gain clamped to the audible range.
    fn total(self) -> f32 {
        (self.base * self.secondary).clamp(0.0, 1.0)
    }
}

/// One playing buffer with its cursor advanced on the output clock.
#[derive(Debug)]
struct Voice {
    /// Voice handle.
    id: VoiceId,

    /// Mixer category applied to this voice.
    category: SoundCategory,

    /// Decoded samples and their source format.
    buffer: PcmBuffer,

    /// Fractional source frame cursor.
    cursor: f64,

    /// Whether the voice wraps at the end of the buffer.
    looping: bool,

    /// Whether the voice can still contribute samples.
    active: bool,
}

/// Mixes decoded voices into one output format.
#[derive(Debug)]
pub struct Mixer {
    /// Output sample rate and channel count.
    format: AudioFormat,

    /// Category gains.
    categories: [CategoryGain; SoundCategory::ALL.len()],

    /// Scheduled voices in insertion order.
    voices: Vec<Voice>,

    /// Next voice handle value.
    next_voice: u64,
}

impl Mixer {
    /// Builds a silent mixer for one output format.
    #[must_use]
    pub fn new(format: AudioFormat) -> Self {
        Self {
            format,
            categories: [CategoryGain::default(); SoundCategory::ALL.len()],
            voices: Vec::new(),
            next_voice: 1,
        }
    }

    /// Returns the mixer's output format.
    #[must_use]
    pub const fn format(&self) -> AudioFormat {
        self.format
    }

    /// Returns the number of voices still contributing audio.
    #[must_use]
    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|voice| voice.active).count()
    }

    /// Returns whether the mixer has no active voices left.
    #[must_use]
    pub fn is_silent(&self) -> bool {
        self.voices.iter().all(|voice| !voice.active)
    }

    /// Adds one decoded buffer under a category and returns its handle.
    pub fn add_voice(
        &mut self,
        buffer: PcmBuffer,
        category: SoundCategory,
        looping: bool,
    ) -> VoiceId {
        let id = VoiceId {
            value: self.next_voice,
        };
        self.next_voice = self.next_voice.wrapping_add(1);
        self.voices.push(Voice {
            id,
            category,
            buffer,
            cursor: 0.0,
            looping,
            active: true,
        });

        id
    }

    /// Stops one voice by handle.
    pub fn stop_voice(&mut self, id: VoiceId) {
        for voice in &mut self.voices {
            if voice.id == id {
                voice.active = false;
            }
        }

        self.voices.retain(|voice| voice.active);
    }

    /// Stops every scheduled voice.
    pub fn stop_all(&mut self) {
        for voice in &mut self.voices {
            voice.active = false;
        }

        self.voices.clear();
    }

    /// Sets the base gain for one category.
    pub fn set_category_gain(&mut self, category: SoundCategory, gain: f32) {
        self.categories[category.index()].base = gain.max(0.0);
    }

    /// Sets the multiplier applied on top of one category's base gain.
    pub fn set_category_secondary_gain(&mut self, category: SoundCategory, gain: f32) {
        self.categories[category.index()].secondary = gain.max(0.0);
    }

    /// Returns the combined gain for one category.
    #[must_use]
    pub fn category_gain(&self, category: SoundCategory) -> f32 {
        self.categories[category.index()].total()
    }

    /// Mixes the next output block, replacing the previous contents.
    ///
    /// The block is interleaved in the mixer's output format. Samples that
    /// fall between source frames use linear interpolation; see the tracked
    /// resampling note below.
    pub fn mix_into(&mut self, output: &mut [f32]) {
        output.fill(0.0);

        let out_channels = usize::from(self.format.channels());

        if out_channels == 0 {
            return;
        }

        for chunk in output.chunks_mut(out_channels) {
            mix_frame(self, chunk);
        }

        self.voices.retain(|voice| voice.active);
    }
}

/// Mixes one interleaved output frame from every active voice.
fn mix_frame(mixer: &mut Mixer, output: &mut [f32]) {
    let out_channels = output.len();

    for index in 0..mixer.voices.len() {
        let category = mixer.voices[index].category;
        let gain = mixer.categories[category.index()].total();
        let output_rate = mixer.format.sample_rate_hz();
        let voice = &mut mixer.voices[index];

        if !voice.active {
            continue;
        }

        for (channel, value) in output.iter_mut().enumerate().take(out_channels) {
            *value += sample_channel(voice, channel, out_channels) * gain;
        }

        advance_voice(voice, output_rate);
    }
}

/// Reads one interpolated output channel from a voice at its cursor.
///
/// TODO(#418): replace the linear resampler with the retail resampling path
/// once the private loopback capture matrix confirms its filter.
fn sample_channel(voice: &Voice, out_channel: usize, out_channels: usize) -> f32 {
    let source_channels = usize::from(voice.buffer.format().channels());
    let frames = voice.buffer.frames();

    if frames == 0 || source_channels == 0 {
        return 0.0;
    }

    let samples = voice.buffer.samples();
    let index = voice.cursor.floor() as usize;
    let next = (index + 1).min(frames - 1);
    let blend = (voice.cursor - index as f64) as f32;

    let channel_for_frame = |frame: usize, channel: usize| -> f32 {
        let source_channel = map_channel(channel, out_channels, source_channels);

        samples
            .get(frame * source_channels + source_channel)
            .copied()
            .unwrap_or(0.0)
    };

    let current = channel_for_frame(index, out_channel);
    let following = channel_for_frame(next, out_channel);

    current + (following - current) * blend
}

/// Maps an output channel to a source channel for buffers with fewer or more channels.
fn map_channel(out_channel: usize, out_channels: usize, source_channels: usize) -> usize {
    match (source_channels, out_channels) {
        (source, target) if source == target => out_channel,
        (1, _) => 0,
        (2, 1) => out_channel.min(1),
        _ => out_channel.min(source_channels - 1),
    }
}

/// Advances one voice cursor by the output frame ratio.
fn advance_voice(voice: &mut Voice, output_rate_hz: u32) {
    let frames = voice.buffer.frames();

    if frames == 0 {
        voice.active = false;

        return;
    }

    let step = f64::from(voice.buffer.format().sample_rate_hz()) / f64::from(output_rate_hz);
    voice.cursor += step;

    if voice.cursor >= frames as f64 {
        if voice.looping {
            voice.cursor = voice.cursor.rem_euclid(frames as f64);
        } else {
            voice.active = false;
        }
    }
}
