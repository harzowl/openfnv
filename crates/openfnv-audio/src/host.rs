//! Native and null audio output hosts.

use std::sync::{Arc, Mutex, PoisonError};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, FromSample, SampleFormat, SizedSample, SupportedBufferSize};
use openfnv_formats_audio::{AudioFormat, PcmBuffer, decode};

use crate::error::{AudioOpenError, AudioPlaybackError};
use crate::mixer::{Mixer, SoundCategory, VoiceId};

/// Mixer format used by the null sink when no native device is available.
const NULL_SAMPLE_RATE_HZ: u32 = 48_000;

/// Stereo channel count used by the null sink.
const NULL_CHANNELS: u16 = 2;

/// Minimum native callback period that avoids scheduler underruns.
const MIN_OUTPUT_PERIOD_FRAMES: u32 = 2_048;

/// Target native callback period duration in milliseconds.
const TARGET_OUTPUT_PERIOD_MS: u32 = 40;

/// Playback host with a native device stream or a silent null sink.
pub struct AudioHost {
    /// Shared mixer filled by the output callback or inspected directly.
    mixer: Arc<Mutex<Mixer>>,

    /// Native stream kept alive for the host's lifetime; `None` for null sink.
    stream: Option<cpal::Stream>,

    /// Currently scheduled one-shot voice.
    active_voice: Option<VoiceId>,
}

impl AudioHost {
    /// Opens the default output device, returning its error so the caller can fall back.
    pub fn open() -> Result<Self, AudioOpenError> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(AudioOpenError::NoOutputDevice)?;
        let supported =
            device
                .default_output_config()
                .map_err(|error| AudioOpenError::Configuration {
                    message: error.to_string(),
                })?;
        let sample_format = supported.sample_format();
        let mut config = supported.config();
        config.buffer_size = output_buffer_size(config.sample_rate, supported.buffer_size());

        let format = AudioFormat::new(config.sample_rate, config.channels).map_err(|error| {
            AudioOpenError::Configuration {
                message: error.to_string(),
            }
        })?;
        let mixer = Arc::new(Mutex::new(Mixer::new(format)));
        let stream = match build_stream(&device, &config, sample_format, Arc::clone(&mixer)) {
            Ok(stream) => stream,
            Err(error) if config.buffer_size != BufferSize::Default => {
                tracing::warn!(%error, "fixed audio buffer rejected; using device default");
                config.buffer_size = BufferSize::Default;

                build_stream(&device, &config, sample_format, Arc::clone(&mixer))?
            }
            Err(error) => return Err(error),
        };
        stream.play().map_err(|error| AudioOpenError::Play {
            message: error.to_string(),
        })?;

        Ok(Self {
            mixer,
            stream: Some(stream),
            active_voice: None,
        })
    }

    /// Builds a silent host using the null sink contract.
    #[must_use]
    pub fn null() -> Self {
        Self::null_with_format(
            AudioFormat::new(NULL_SAMPLE_RATE_HZ, NULL_CHANNELS).expect("valid null format"),
        )
    }

    /// Builds a silent host with an explicit mixer format for tests.
    #[must_use]
    pub fn null_with_format(format: AudioFormat) -> Self {
        Self {
            mixer: Arc::new(Mutex::new(Mixer::new(format))),
            stream: None,
            active_voice: None,
        }
    }

    /// Decodes and starts one monophonic voice clip, replacing any active clip.
    pub fn play_voice_bytes(&mut self, bytes: &[u8]) -> Result<VoiceId, AudioPlaybackError> {
        let buffer = decode(bytes)?;

        Ok(self.play_voice(buffer))
    }

    /// Starts one decoded voice clip, replacing any active clip.
    pub fn play_voice(&mut self, buffer: PcmBuffer) -> VoiceId {
        self.stop_active();

        let id = self.mixer().add_voice(buffer, SoundCategory::Voice, false);
        self.active_voice = Some(id);

        id
    }

    /// Stops the active voice, if one was started.
    pub fn stop_active(&mut self) {
        if let Some(id) = self.active_voice.take() {
            self.mixer().stop_voice(id);
        }
    }

    /// Returns whether a native device stream is active.
    #[must_use]
    pub fn has_native_output(&self) -> bool {
        self.stream.is_some()
    }

    /// Returns the number of active voices in the mixer.
    #[must_use]
    pub fn active_voices(&self) -> usize {
        self.mixer().active_voices()
    }

    /// Locks the shared mixer, recovering after a callback panic.
    fn mixer(&self) -> std::sync::MutexGuard<'_, Mixer> {
        self.mixer.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Chooses a native output period that leaves room for scheduler jitter without
/// exceeding the device's supported buffer range.
fn output_buffer_size(sample_rate: u32, supported: &SupportedBufferSize) -> BufferSize {
    let SupportedBufferSize::Range { min, max } = *supported else {
        return BufferSize::Default;
    };
    let target = sample_rate
        .div_ceil(1_000 / TARGET_OUTPUT_PERIOD_MS)
        .max(MIN_OUTPUT_PERIOD_FRAMES)
        .checked_next_power_of_two()
        .unwrap_or(u32::MAX);

    BufferSize::Fixed(target.clamp(min, max))
}

/// Builds one typed output stream for the device sample format.
fn build_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    format: SampleFormat,
    mixer: Arc<Mutex<Mixer>>,
) -> Result<cpal::Stream, AudioOpenError> {
    match format {
        SampleFormat::F32 => build_typed::<f32>(device, config, mixer),
        SampleFormat::F64 => build_typed::<f64>(device, config, mixer),
        SampleFormat::I8 => build_typed::<i8>(device, config, mixer),
        SampleFormat::I16 => build_typed::<i16>(device, config, mixer),
        SampleFormat::I32 => build_typed::<i32>(device, config, mixer),
        SampleFormat::U8 => build_typed::<u8>(device, config, mixer),
        SampleFormat::U16 => build_typed::<u16>(device, config, mixer),
        SampleFormat::U32 => build_typed::<u32>(device, config, mixer),
        other => Err(AudioOpenError::UnsupportedSampleFormat {
            format: other.to_string(),
        }),
    }
}

/// Builds an output stream whose callback mixes f32 data into sample type `T`.
fn build_typed<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mixer: Arc<Mutex<Mixer>>,
) -> Result<cpal::Stream, AudioOpenError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let mut scratch = Vec::new();
    let error_callback = |error| tracing::warn!(%error, "audio output stream error");

    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                if channels == 0 {
                    data.fill(T::EQUILIBRIUM);

                    return;
                }

                scratch.resize(data.len(), 0.0f32);

                let mut mixer = mixer.lock().unwrap_or_else(PoisonError::into_inner);
                mixer.mix_into(&mut scratch);
                drop(mixer);

                for (output, sample) in data.iter_mut().zip(scratch.iter()) {
                    *output = T::from_sample(*sample);
                }
            },
            error_callback,
            None,
        )
        .map_err(|error| AudioOpenError::Stream {
            message: error.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_periods_long_enough_to_avoid_scheduler_underruns() {
        let range = SupportedBufferSize::Range {
            min: 1,
            max: 4_194_304,
        };

        assert_eq!(output_buffer_size(44_100, &range), BufferSize::Fixed(2_048));
        assert_eq!(output_buffer_size(48_000, &range), BufferSize::Fixed(2_048));
        assert_eq!(output_buffer_size(96_000, &range), BufferSize::Fixed(4_096));
    }

    #[test]
    fn respects_device_buffer_limits_and_unknown_control() {
        let short = SupportedBufferSize::Range {
            min: 64,
            max: 1_024,
        };
        assert_eq!(output_buffer_size(48_000, &short), BufferSize::Fixed(1_024));

        let long = SupportedBufferSize::Range {
            min: 4_096,
            max: 16_384,
        };
        assert_eq!(output_buffer_size(44_100, &long), BufferSize::Fixed(4_096));
        assert_eq!(
            output_buffer_size(48_000, &SupportedBufferSize::Unknown),
            BufferSize::Default
        );
    }
}
