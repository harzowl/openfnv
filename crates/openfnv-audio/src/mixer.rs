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

/// Gain state for every mixer category keyed by its named role.
#[derive(Debug, Clone, Copy, Default)]
struct CategoryGains {
    /// Gain applied to the master category.
    master: CategoryGain,

    /// Gain applied to footstep categories.
    footsteps: CategoryGain,

    /// Gain applied to spoken dialogue and voice categories.
    voice: CategoryGain,

    /// Gain applied to effects categories.
    effects: CategoryGain,

    /// Gain applied to music categories.
    music: CategoryGain,

    /// Gain applied to radio categories.
    radio: CategoryGain,
}

impl CategoryGains {
    /// Returns the gain state for one category.
    fn get(&self, category: SoundCategory) -> CategoryGain {
        match category {
            SoundCategory::Master => self.master,
            SoundCategory::Footsteps => self.footsteps,
            SoundCategory::Voice => self.voice,
            SoundCategory::Effects => self.effects,
            SoundCategory::Music => self.music,
            SoundCategory::Radio => self.radio,
        }
    }

    /// Returns mutable gain state for one category.
    fn get_mut(&mut self, category: SoundCategory) -> &mut CategoryGain {
        match category {
            SoundCategory::Master => &mut self.master,
            SoundCategory::Footsteps => &mut self.footsteps,
            SoundCategory::Voice => &mut self.voice,
            SoundCategory::Effects => &mut self.effects,
            SoundCategory::Music => &mut self.music,
            SoundCategory::Radio => &mut self.radio,
        }
    }
}

/// Cursor, looping and active state of one playing voice.
#[derive(Debug)]
struct VoicePlayback {
    /// Fractional source frame cursor.
    cursor: f64,

    /// Whether the voice wraps at the end of the buffer.
    looping: bool,

    /// Whether the voice can still contribute samples.
    active: bool,
}

impl VoicePlayback {
    /// Starts an active playback cursor at the beginning of a buffer.
    fn new(looping: bool) -> Self {
        Self {
            cursor: 0.0,
            looping,
            active: true,
        }
    }

    /// Returns the fractional source frame cursor.
    fn cursor(&self) -> f64 {
        self.cursor
    }

    /// Returns whether playback can still contribute samples.
    fn is_active(&self) -> bool {
        self.active
    }

    /// Stops playback without discarding the voice slot.
    fn stop(&mut self) {
        self.active = false;
    }

    /// Advances the cursor by one output frame at the given source rate.
    fn advance(&mut self, frames: usize, source_rate_hz: u32, output_rate_hz: u32) {
        if frames == 0 {
            self.active = false;

            return;
        }

        let step = f64::from(source_rate_hz) / f64::from(output_rate_hz);
        self.cursor += step;

        if self.cursor >= frames as f64 {
            if self.looping {
                self.cursor = self.cursor.rem_euclid(frames as f64);
            } else {
                self.active = false;
            }
        }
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

    /// Fractional cursor, looping and active state.
    playback: VoicePlayback,
}

/// Monotonic allocator for scheduled mixer voice handles.
#[derive(Debug)]
struct VoiceAllocator {
    /// Next voice handle value.
    next_voice: u64,
}

impl VoiceAllocator {
    /// Starts allocation at voice handle one.
    fn new() -> Self {
        Self { next_voice: 1 }
    }

    /// Reserves and returns the next voice handle.
    fn allocate(&mut self) -> VoiceId {
        let id = VoiceId {
            value: self.next_voice,
        };
        self.next_voice = self.next_voice.wrapping_add(1);

        id
    }
}

/// Mixes decoded voices into one output format.
#[derive(Debug)]
pub struct Mixer {
    /// Output sample rate and channel count.
    format: AudioFormat,

    /// Category gains addressable by their named mixer category.
    categories: CategoryGains,

    /// Scheduled voices in insertion order.
    voices: Vec<Voice>,

    /// Monotonic voice handle allocator.
    allocator: VoiceAllocator,
}

impl Mixer {
    /// Builds a silent mixer for one output format.
    #[must_use]
    pub fn new(format: AudioFormat) -> Self {
        Self {
            format,
            categories: CategoryGains::default(),
            voices: Vec::new(),
            allocator: VoiceAllocator::new(),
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
        self.voices
            .iter()
            .filter(|voice| voice.playback.is_active())
            .count()
    }

    /// Returns whether the mixer has no active voices left.
    #[must_use]
    pub fn is_silent(&self) -> bool {
        self.voices.iter().all(|voice| !voice.playback.is_active())
    }

    /// Adds one decoded buffer under a category and returns its handle.
    pub fn add_voice(
        &mut self,
        buffer: PcmBuffer,
        category: SoundCategory,
        looping: bool,
    ) -> VoiceId {
        let id = self.allocator.allocate();
        self.voices.push(Voice {
            id,
            category,
            buffer,
            playback: VoicePlayback::new(looping),
        });

        id
    }

    /// Stops one voice by handle.
    pub fn stop_voice(&mut self, id: VoiceId) {
        for voice in &mut self.voices {
            if voice.id == id {
                voice.playback.stop();
            }
        }

        self.voices.retain(|voice| voice.playback.is_active());
    }

    /// Stops every scheduled voice.
    pub fn stop_all(&mut self) {
        for voice in &mut self.voices {
            voice.playback.stop();
        }

        self.voices.clear();
    }

    /// Sets the base gain for one category.
    pub fn set_category_gain(&mut self, category: SoundCategory, gain: f32) {
        self.categories.get_mut(category).base = gain.max(0.0);
    }

    /// Sets the multiplier applied on top of one category's base gain.
    pub fn set_category_secondary_gain(&mut self, category: SoundCategory, gain: f32) {
        self.categories.get_mut(category).secondary = gain.max(0.0);
    }

    /// Returns the combined gain for one category.
    #[must_use]
    pub fn category_gain(&self, category: SoundCategory) -> f32 {
        self.categories.get(category).total()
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

        self.voices.retain(|voice| voice.playback.is_active());
    }
}

/// Mixes one interleaved output frame from every active voice.
fn mix_frame(mixer: &mut Mixer, output: &mut [f32]) {
    let out_channels = output.len();

    for index in 0..mixer.voices.len() {
        let category = mixer.voices[index].category;
        let gain = mixer.categories.get(category).total();
        let output_rate = mixer.format.sample_rate_hz();
        let voice = &mut mixer.voices[index];

        if !voice.playback.is_active() {
            continue;
        }

        for (channel, value) in output.iter_mut().enumerate().take(out_channels) {
            *value += sample_channel(voice, channel, out_channels) * gain;
        }

        voice.playback.advance(
            voice.buffer.frames(),
            voice.buffer.format().sample_rate_hz(),
            output_rate,
        );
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
    let cursor = voice.playback.cursor();
    let index = cursor.floor() as usize;
    let next = (index + 1).min(frames - 1);
    let blend = (cursor - index as f64) as f32;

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
