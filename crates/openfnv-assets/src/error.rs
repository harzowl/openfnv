//! Errors returned while opening the game data.

use std::fmt;

/// Display name of one game archive in open-failure messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveName {
    /// Archive file name without its host directory.
    name: String,
}

impl ArchiveName {
    /// Wraps one archive file name.
    pub(crate) fn new(name: String) -> Self {
        Self { name }
    }

    /// Returns the archive file name without its host directory.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl From<String> for ArchiveName {
    fn from(name: String) -> Self {
        Self::new(name)
    }
}

impl From<&str> for ArchiveName {
    fn from(name: &str) -> Self {
        Self::new(name.to_owned())
    }
}

impl fmt::Display for ArchiveName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}

/// Failure opening one named game archive.
#[derive(Debug, thiserror::Error)]
#[error("cannot open {name}: {source}")]
pub struct ArchiveFailure {
    /// Named in the message so the missing file is identifiable.
    pub name: ArchiveName,

    /// Underlying BSA parse or I/O failure.
    #[source]
    pub source: openfnv_formats_bsa::BsaError,
}

impl ArchiveFailure {
    /// Pairs an archive name with the underlying open failure.
    pub(crate) fn new(name: ArchiveName, source: openfnv_formats_bsa::BsaError) -> Self {
        Self { name, source }
    }

    /// Returns the archive file name without its host directory.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Returns the underlying BSA parse or I/O failure.
    #[must_use]
    pub fn cause(&self) -> &openfnv_formats_bsa::BsaError {
        &self.source
    }
}

/// A game archive could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// One of the required archives is missing or malformed.
    #[error(transparent)]
    Archive {
        /// Named archive open failure.
        failure: ArchiveFailure,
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
