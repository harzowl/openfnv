//! Errors returned while opening the game data.

/// A game archive could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// One of the required archives is missing or malformed.
    #[error("cannot open {name}: {source}")]
    Archive {
        /// The archive file name.
        name: String,

        /// The archive error.
        #[source]
        source: openfnv_formats_bsa::BsaError,
    },
}

/// A result with the asset error.
pub type Result<T> = std::result::Result<T, AssetError>;
