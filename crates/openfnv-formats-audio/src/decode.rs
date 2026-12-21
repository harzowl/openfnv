//! Container detection and per-format decoding.

use std::io::Cursor;

use crate::error::{AudioFormatError, Result};
use crate::pcm::{AudioFormat, PcmBuffer};

/// Ogg container capture pattern.
const OGG_CAPTURE: &[u8] = b"OggS";

/// RIFF container signature.
const RIFF_MAGIC: &[u8] = b"RIFF";

/// WAVE form type at bytes 8..12.
const WAVE_MAGIC: &[u8] = b"WAVE";

/// ID3v2 tag prefix used by MP3 files.
const ID3_MAGIC: &[u8] = b"ID3";

/// MPEG frame sync mask for the first two sync bits.
const MPEG_SYNC_MASK: u8 = 0xe0;

/// MPEG frame sync pattern in the first byte.
const MPEG_SYNC_PATTERN: u8 = 0xe0;

impl PcmBuffer {
    /// Decodes a shipped audio asset by inspecting its container header.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.starts_with(OGG_CAPTURE) {
            return Self::decode_ogg(bytes);
        }

        if bytes.starts_with(RIFF_MAGIC) && bytes.get(8..12) == Some(WAVE_MAGIC) {
            return Self::decode_wav(bytes);
        }

        if bytes.starts_with(ID3_MAGIC) || has_mpeg_frame_sync(bytes) {
            return Self::decode_mp3(bytes);
        }

        Err(AudioFormatError::UnrecognisedFormat)
    }

    /// Decodes an Ogg Vorbis stream through `lewton`.
    pub fn decode_ogg(bytes: &[u8]) -> Result<Self> {
        let message = |error: lewton::VorbisError| AudioFormatError::Ogg {
            message: error.to_string(),
        };
        let mut reader =
            lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes)).map_err(message)?;
        let format = AudioFormat::new(
            reader.ident_hdr.audio_sample_rate,
            u16::from(reader.ident_hdr.audio_channels),
        )?;
        let mut samples = Vec::new();

        while let Some(packet) = reader.read_dec_packet_itl().map_err(message)? {
            samples.extend(packet.into_iter().map(|sample| f32::from(sample) / 32768.0));
        }

        Ok(Self::builder().format(format).samples(samples).build())
    }

    /// Decodes a RIFF/WAVE stream through `hound`.
    pub fn decode_wav(bytes: &[u8]) -> Result<Self> {
        let message = |error: hound::Error| AudioFormatError::Wav {
            message: error.to_string(),
        };
        let mut reader = hound::WavReader::new(Cursor::new(bytes)).map_err(message)?;
        let spec = reader.spec();
        let format = AudioFormat::new(spec.sample_rate, spec.channels)?;
        let samples = match spec.sample_format {
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(message)?,
            hound::SampleFormat::Int => {
                let scale = integer_sample_scale(spec.bits_per_sample);

                reader
                    .samples::<i32>()
                    .map(|sample| sample.map(|value| value as f32 / scale).map_err(message))
                    .collect::<std::result::Result<Vec<_>, _>>()?
            }
        };

        Ok(Self::builder().format(format).samples(samples).build())
    }

    /// Decodes an MP3 stream through the safe minimp3-compatible `nanomp3` decoder.
    pub fn decode_mp3(bytes: &[u8]) -> Result<Self> {
        let decoded = nanomp3::decode_all::<f32>(bytes);

        if decoded.format_changed {
            return Err(AudioFormatError::InvalidFormat {
                reason: "MP3 stream changes format between frames",
            });
        }

        let channels = decoded.channels.ok_or_else(no_mp3_frames)?;
        let format = AudioFormat::new(decoded.sample_rate, u16::from(channels.num()))?;

        Ok(Self::builder()
            .format(format)
            .samples(decoded.samples)
            .build())
    }
}

/// Returns whether a byte stream starts with an MPEG audio frame sync.
fn has_mpeg_frame_sync(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0] & MPEG_SYNC_MASK == MPEG_SYNC_PATTERN && bytes[1] & 0x18 != 0x18
}

/// Returns the full-scale divisor for one integer WAV bit depth.
fn integer_sample_scale(bits_per_sample: u16) -> f32 {
    let shift = bits_per_sample.saturating_sub(1).min(31);

    (1u64 << shift) as f32
}

/// Builds the error returned when an MP3 stream contains no audio frames.
fn no_mp3_frames() -> AudioFormatError {
    AudioFormatError::Mp3 {
        message: "no frames decoded".to_string(),
    }
}
