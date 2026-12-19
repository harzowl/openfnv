//! Errors returned by audio output and playback entry points.

/// Opening the native output device failed; a null sink can take over.
#[derive(Debug, thiserror::Error)]
pub enum AudioOpenError {
    /// No default output device exists.
    #[error("no default audio output device")]
    NoOutputDevice,

    /// The device default configuration could not be read.
    #[error("cannot read audio output configuration: {message}")]
    Configuration {
        /// Device query error description.
        message: String,
    },

    /// The device rejected the output stream.
    #[error("cannot open audio output stream: {message}")]
    Stream {
        /// Stream-building error description.
        message: String,
    },

    /// The output stream could not be started.
    #[error("cannot start audio output stream: {message}")]
    Play {
        /// Stream-start error description.
        message: String,
    },

    /// The default output format uses an unsupported sample format.
    #[error("unsupported audio sample format {format}")]
    UnsupportedSampleFormat {
        /// Sample-format name reported by the backend.
        format: String,
    },
}

/// Decoding or scheduling one voice clip failed.
#[derive(Debug, thiserror::Error)]
pub enum AudioPlaybackError {
    /// The encoded audio could not be decoded.
    #[error(transparent)]
    Decode {
        /// Underlying decoder error.
        #[from]
        source: openfnv_formats_audio::AudioFormatError,
    },
}
