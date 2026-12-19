#![deny(unsafe_code)]

//! Decoders for the audio containers shipped with Fallout: New Vegas.
//!
//! The crate exposes one decoded PCM representation for Ogg Vorbis, WAV and
//! MP3 assets. Mixing, playback, attenuation and caching belong to
//! `openfnv-audio`; this crate only turns encoded bytes into samples.

mod decode;
mod error;
mod pcm;

#[cfg(test)]
mod tests;

pub use decode::{decode, decode_mp3, decode_ogg, decode_wav};
pub use error::{AudioFormatError, Result};
pub use pcm::{AudioFormat, PcmBuffer};
