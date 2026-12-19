//! Errors returned by audio decoders.

/// An audio asset could not be decoded.
#[derive(Debug, thiserror::Error)]
pub enum AudioFormatError {
    /// The container magic did not match a supported format.
    #[error("unrecognised audio container")]
    UnrecognisedFormat,

    /// The format declared an impossible format value.
    #[error("invalid audio format: {reason}")]
    InvalidFormat {
        /// Why the decoded format was rejected.
        reason: &'static str,
    },

    /// Ogg Vorbis decoding failed.
    #[error("cannot decode Ogg Vorbis audio: {message}")]
    Ogg {
        /// Decoder error description.
        message: String,
    },

    /// WAV decoding failed.
    #[error("cannot decode WAV audio: {message}")]
    Wav {
        /// Decoder error description.
        message: String,
    },

    /// MP3 decoding failed.
    #[error("cannot decode MP3 audio: {message}")]
    Mp3 {
        /// Decoder error description.
        message: String,
    },
}

/// Result alias for decoder operations.
pub type Result<T> = std::result::Result<T, AudioFormatError>;
