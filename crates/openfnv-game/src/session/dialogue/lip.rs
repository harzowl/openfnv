//! Fallout: New Vegas `.lip` facial animation decoding and weight sampling.

use openfnv_core::Seconds;

/// Number of phoneme weight channels in one `.lip` frame.
const PHONEME_COUNT: usize = 16;

/// Number of modifier weight channels in one `.lip` frame.
const MODIFIER_COUNT: usize = 17;

/// Bytes in one stored `.lip` frame.
const FRAME_BYTES: usize = (PHONEME_COUNT + MODIFIER_COUNT) * 4;

/// Header bytes before the compressed or raw frame data.
const FILE_HEADER_BYTES: usize = 12;

/// Header bytes after decompression before the frame payload.
const PAYLOAD_HEADER_BYTES: usize = 8;

/// Frames per second used by the lip keyframes.
const FRAME_RATE: f32 = 30.0;

/// Largest accepted decompressed `.lip` payload.
const MAX_DECOMPRESSED_BYTES: usize = 16 * 1024 * 1024;

/// Largest accepted frame count in one `LipSync`.
const MAX_FRAME_COUNT: usize = 1_000_000;

/// Error returned when a `.lip` file cannot be decoded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LipError {
    /// The file ended before a required field or frame.
    #[error("lip file is truncated at offset {offset}")]
    Truncated {
        /// Byte offset where reading ran out.
        offset: usize,
    },

    /// The file declares a version this reader does not accept.
    #[error("unsupported lip file version {version}")]
    UnsupportedVersion {
        /// Version word from the file header.
        version: u32,
    },

    /// The header or frame count exceeds a safe bound.
    #[error("lip file declares too much data: {field} = {value}")]
    TooLarge {
        /// Field whose value exceeded the bound.
        field: &'static str,

        /// Declared value.
        value: usize,
    },

    /// Compressed payload reached end before producing enough bytes.
    #[error("lip compressed stream is truncated")]
    TruncatedCompressed,

    /// A frame contains a non-finite weight.
    #[error("lip frame {frame} contains a non-finite weight")]
    NonFiniteWeight {
        /// Frame index containing the invalid value.
        frame: usize,
    },

    /// The file has no frames.
    #[error("lip file contains no frames")]
    Empty,
}

/// Named phoneme weight channels written by `.lip` frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhonemeChannel {
    /// Open "ah" sound.
    Aah,

    /// Wide "ah" sound.
    BigAah,

    /// Closed-lip "b", "m" or "p" sound.
    Bmp,

    /// "ch", "j" or "sh" sound.
    ChJSh,

    /// "d", "s" or "t" sound.
    Dst,

    /// Long "ee" sound.
    Eee,

    /// Short "e" sound.
    Eh,

    /// "f" or "v" sound.
    Fv,

    /// Short "i" sound.
    I,

    /// Hard "k" sound.
    K,

    /// Nasal "n" sound.
    N,

    /// Open "oh" sound.
    Oh,

    /// Rounded "oo" sound.
    OohQ,

    /// Rhotic "r" sound.
    R,

    /// "th" sound.
    Th,

    /// Rounded "w" sound.
    W,
}

impl PhonemeChannel {
    /// Every phoneme channel in `.lip` frame order.
    pub const ALL: [Self; PHONEME_COUNT] = [
        Self::Aah,
        Self::BigAah,
        Self::Bmp,
        Self::ChJSh,
        Self::Dst,
        Self::Eee,
        Self::Eh,
        Self::Fv,
        Self::I,
        Self::K,
        Self::N,
        Self::Oh,
        Self::OohQ,
        Self::R,
        Self::Th,
        Self::W,
    ];

    /// Returns the channel's index in a `.lip` frame.
    #[must_use]
    const fn index(self) -> usize {
        match self {
            Self::Aah => 0,
            Self::BigAah => 1,
            Self::Bmp => 2,
            Self::ChJSh => 3,
            Self::Dst => 4,
            Self::Eee => 5,
            Self::Eh => 6,
            Self::Fv => 7,
            Self::I => 8,
            Self::K => 9,
            Self::N => 10,
            Self::Oh => 11,
            Self::OohQ => 12,
            Self::R => 13,
            Self::Th => 14,
            Self::W => 15,
        }
    }
}

/// One sampled set of phoneme and modifier weights.
#[derive(Debug, Clone, PartialEq)]
pub struct LipWeights {
    /// Phoneme weights in [`PhonemeChannel::ALL`] order, always 16 entries.
    phonemes: Vec<f32>,

    /// Modifier weights in `.lip` frame order, always 17 entries.
    modifiers: Vec<f32>,
}

impl Default for LipWeights {
    fn default() -> Self {
        Self {
            phonemes: vec![0.0; PHONEME_COUNT],
            modifiers: vec![0.0; MODIFIER_COUNT],
        }
    }
}

impl LipWeights {
    /// Returns one phoneme channel's weight.
    #[must_use]
    pub fn phoneme(&self, channel: PhonemeChannel) -> f32 {
        self.phonemes.get(channel.index()).copied().unwrap_or(0.0)
    }

    /// Returns every phoneme channel weight in frame order.
    #[must_use]
    pub fn phonemes(&self) -> &[f32] {
        &self.phonemes
    }

    /// Returns every modifier channel weight in frame order.
    #[must_use]
    pub fn modifiers(&self) -> &[f32] {
        &self.modifiers
    }

    /// Returns a provisional mouth-open amount from the open-vowel channels.
    ///
    /// TODO(#529): replace this scalar with per-phoneme `.tri` facial morph
    /// weights once the FaceGen morph evaluator lands under #29.
    #[must_use]
    pub fn jaw_open(&self) -> f32 {
        [
            PhonemeChannel::Aah,
            PhonemeChannel::BigAah,
            PhonemeChannel::Eh,
            PhonemeChannel::Oh,
            PhonemeChannel::OohQ,
        ]
        .into_iter()
        .map(|channel| self.phoneme(channel))
        .fold(0.0f32, f32::max)
        .clamp(0.0, 1.0)
    }
}

/// Decoded dialogue lip-sync animation with its frame timing value.
#[derive(Debug, Clone, PartialEq)]
pub struct LipSync {
    /// Header timing value retained for the voice-completion transition.
    timing: i32,

    /// Decoded weights for each 30 Hz frame.
    frames: Vec<LipWeights>,
}

impl LipSync {
    /// Decodes one `.lip` asset from its container bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, LipError> {
        let LipHeader {
            version,
            uncompressed_size,
            compressed,
        } = read_file_header(bytes)?;

        if version != 1 {
            return Err(LipError::UnsupportedVersion { version });
        }

        if uncompressed_size > MAX_DECOMPRESSED_BYTES {
            return Err(LipError::TooLarge {
                field: "uncompressed size",
                value: uncompressed_size,
            });
        }

        let payload = &bytes[FILE_HEADER_BYTES..];
        let data = if compressed {
            decompress(payload, uncompressed_size)?
        } else {
            payload.to_vec()
        };

        decode_payload(&data)
    }

    /// Returns the header's timing value used by the voice completion fade.
    #[must_use]
    pub const fn timing_value(&self) -> i32 {
        self.timing
    }

    /// Returns the number of decoded frames.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Returns the 1/30 second interval between stored frames.
    #[must_use]
    pub fn frame_duration() -> Seconds {
        Seconds::new(1.0 / FRAME_RATE)
    }

    /// Samples interpolated weights at a playback time from line start.
    ///
    /// Frame times advance at 30 Hz. Weights fade to silence once playback
    /// passes the final frame.
    #[must_use]
    pub fn weights_at(&self, time: Seconds) -> LipWeights {
        // TODO(#529): confirm end-of-line delay and modifier exaggeration scaling
        // against a retail dialogue capture.
        let elapsed = time.value().max(0.0);
        let position = elapsed * FRAME_RATE;
        let last = self.frames.len();

        if last == 0 || position >= last as f32 {
            return LipWeights::default();
        }

        let index = position.floor() as usize;
        let next = (index + 1).min(last - 1);
        let blend = position - index as f32;

        if blend <= f32::EPSILON || index == next {
            return self.frames[index].clone();
        }

        interpolate(&self.frames[index], &self.frames[next], blend)
    }
}

/// Decoded fields of the 12-byte `.lip` file header.
struct LipHeader {
    /// File version word; only version 1 carries the supported frame layout.
    version: u32,

    /// Uncompressed payload size declared by the header in bytes.
    uncompressed_size: usize,

    /// Whether `flags` bit 0 selects the zero-run compressed payload stream.
    compressed: bool,
}

/// Reads the 12-byte `.lip` header.
fn read_file_header(bytes: &[u8]) -> Result<LipHeader, LipError> {
    if bytes.len() < FILE_HEADER_BYTES {
        return Err(LipError::Truncated {
            offset: bytes.len(),
        });
    }

    let version = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let uncompressed = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let flags = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);

    Ok(LipHeader {
        version,
        uncompressed_size: uncompressed,
        compressed: flags & 1 != 0,
    })
}

/// Decompresses the zero-run encoded lip payload.
fn decompress(payload: &[u8], limit: usize) -> Result<Vec<u8>, LipError> {
    let mut output = Vec::new();
    let mut index = 0;

    while index < payload.len() {
        let value = payload[index];
        index += 1;

        if value != 0 {
            output.push(value);
            continue;
        }

        let Some(count) = payload
            .get(index..index + 2)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
        else {
            return Err(LipError::TruncatedCompressed);
        };
        index += 2;

        let count = usize::from(count);

        if output.len().saturating_add(count) > limit {
            return Err(LipError::TooLarge {
                field: "decompressed stream",
                value: output.len().saturating_add(count),
            });
        }

        output.resize(output.len() + count, 0);
    }

    Ok(output)
}

/// Parses the decompressed frame table.
fn decode_payload(data: &[u8]) -> Result<LipSync, LipError> {
    if data.len() < PAYLOAD_HEADER_BYTES {
        return Err(LipError::Truncated { offset: data.len() });
    }

    let frame_count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let timing = i32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let required = payload_length(frame_count)?;

    if data.len() < required {
        return Err(LipError::Truncated { offset: data.len() });
    }

    let mut frames = Vec::with_capacity(frame_count);

    for frame in 0..frame_count {
        let start = PAYLOAD_HEADER_BYTES + frame * FRAME_BYTES;
        let slice = data
            .get(start..start + FRAME_BYTES)
            .ok_or(LipError::Truncated { offset: data.len() })?;

        frames.push(decode_frame(slice, frame)?);
    }

    Ok(LipSync { timing, frames })
}

/// Validates the frame count and returns the required payload byte count.
fn payload_length(frame_count: usize) -> Result<usize, LipError> {
    if frame_count == 0 {
        return Err(LipError::Empty);
    }

    if frame_count > MAX_FRAME_COUNT {
        return Err(LipError::TooLarge {
            field: "frame count",
            value: frame_count,
        });
    }

    let too_large = || LipError::TooLarge {
        field: "frame payload",
        value: frame_count,
    };
    let frame_bytes = frame_count
        .checked_mul(FRAME_BYTES)
        .ok_or_else(&too_large)?;

    PAYLOAD_HEADER_BYTES
        .checked_add(frame_bytes)
        .ok_or_else(too_large)
}

/// Decodes one 33-float frame.
fn decode_frame(bytes: &[u8], frame: usize) -> Result<LipWeights, LipError> {
    let mut phonemes = vec![0.0f32; PHONEME_COUNT];
    let mut modifiers = vec![0.0f32; MODIFIER_COUNT];

    for (index, value) in phonemes.iter_mut().enumerate() {
        *value = read_weight(bytes, index, frame)?;
    }

    for (index, value) in modifiers.iter_mut().enumerate() {
        *value = read_weight(bytes, PHONEME_COUNT + index, frame)?;
    }

    Ok(LipWeights {
        phonemes,
        modifiers,
    })
}

/// Reads and validates one little-endian weight.
fn read_weight(bytes: &[u8], channel: usize, frame: usize) -> Result<f32, LipError> {
    let start = channel * 4;
    let value = bytes
        .get(start..start + 4)
        .map(|raw| f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
        .ok_or(LipError::Truncated { offset: start })?;

    if !value.is_finite() {
        return Err(LipError::NonFiniteWeight { frame });
    }

    Ok(value)
}

/// Interpolates two frames by a normalized blend value.
fn interpolate(first: &LipWeights, second: &LipWeights, blend: f32) -> LipWeights {
    let mut phonemes = vec![0.0f32; PHONEME_COUNT];
    let mut modifiers = vec![0.0f32; MODIFIER_COUNT];

    for (output, (a, b)) in phonemes
        .iter_mut()
        .zip(first.phonemes.iter().zip(second.phonemes.iter()))
    {
        *output = a + (b - a) * blend;
    }

    for (output, (a, b)) in modifiers
        .iter_mut()
        .zip(first.modifiers.iter().zip(second.modifiers.iter()))
    {
        *output = a + (b - a) * blend;
    }

    LipWeights {
        phonemes,
        modifiers,
    }
}
