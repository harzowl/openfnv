//! Decoded PCM buffers shared by decoders and the mixer.

use crate::error::{AudioFormatError, Result};

/// Sample rate and channel count of a decoded PCM stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Samples per second per channel.
    sample_rate_hz: u32,

    /// Interleaved channel count.
    channels: u16,
}

impl AudioFormat {
    /// Builds one validated PCM format.
    ///
    /// Both a non-zero rate and at least one channel are required.
    pub fn new(sample_rate_hz: u32, channels: u16) -> Result<Self> {
        if sample_rate_hz == 0 {
            return Err(AudioFormatError::InvalidFormat {
                reason: "sample rate is zero",
            });
        }

        if channels == 0 {
            return Err(AudioFormatError::InvalidFormat {
                reason: "channel count is zero",
            });
        }

        Ok(Self {
            sample_rate_hz,
            channels,
        })
    }

    /// Returns the sample rate in hertz.
    #[must_use]
    pub const fn sample_rate_hz(self) -> u32 {
        self.sample_rate_hz
    }

    /// Returns the interleaved channel count.
    #[must_use]
    pub const fn channels(self) -> u16 {
        self.channels
    }
}

/// Interleaved floating-point PCM samples.
#[derive(Debug, Clone, PartialEq)]
pub struct PcmBuffer {
    /// Sample rate and channel count of `samples`.
    format: AudioFormat,

    /// Interleaved samples in the `-1..=1` range.
    samples: Vec<f32>,
}

#[bon::bon]
impl PcmBuffer {
    /// Wraps decoded interleaved samples with their format.
    ///
    /// The sample count is trimmed to a whole number of frames when the
    /// decoder returns trailing partial data.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn from_samples(format: AudioFormat, mut samples: Vec<f32>) -> Self {
        let channels = usize::from(format.channels());

        let remainder = samples.len() % channels;

        if remainder != 0 {
            samples.truncate(samples.len() - remainder);
        }

        Self { format, samples }
    }

    /// Returns the sample rate and channel count.
    #[must_use]
    pub const fn format(&self) -> AudioFormat {
        self.format
    }

    /// Returns the interleaved sample slice.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Returns the number of interleaved sample frames.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.format.channels())
    }

    /// Returns whether the buffer contains no frames.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}
