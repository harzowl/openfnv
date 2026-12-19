#![deny(unsafe_code)]

//! Project-owned audio mixer and playback output.
//!
//! The mixer evaluates category gains, voice cursors, resampling and sample
//! layout conversion in project code. `cpal` is only the device output
//! adapter. Headless runs use the null sink with the same mixer contract.

mod error;
mod host;
mod mixer;

#[cfg(test)]
mod tests;

pub use error::{AudioOpenError, AudioPlaybackError};
pub use host::AudioHost;
pub use mixer::{Mixer, SoundCategory, VoiceId};
