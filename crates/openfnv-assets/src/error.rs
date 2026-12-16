//! Errors returned while opening the game data.

/// A game archive could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// One of the required archives is missing or malformed.
    #[error("cannot open {name}: {source}")]
    Archive {
        /// Named in the message so the missing file is identifiable.
        name: String,

        /// Underlying BSA parse or I/O failure.
        #[source]
        source: openfnv_formats_bsa::BsaError,
    },

    /// The game data directory could not be listed for add-on archives.
    #[error("cannot read the game data directory: {source}")]
    Directory {
        /// Underlying directory listing failure.
        #[source]
        source: std::io::Error,
    },
}

/// Result type for archive opening; reads return `Option` instead.
pub type Result<T> = std::result::Result<T, AssetError>;
