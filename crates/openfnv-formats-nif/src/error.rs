//! Errors returned by the NIF reader.

use std::io;
use std::path::PathBuf;

/// A NIF file could not be read.
#[derive(Debug, thiserror::Error)]
pub enum NifError {
    /// Reading the file failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Mesh path used in the diagnostic.
        path: PathBuf,

        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// A field runs past the end of the file.
    #[error("unexpected end of NIF data at offset {offset}")]
    UnexpectedEof {
        /// Absolute byte offset.
        offset: usize,
    },

    /// The file does not start with a Gamebryo format line.
    #[error("missing Gamebryo format line")]
    MissingFormatLine,

    /// The numeric version is not 20.2.0.7.
    #[error("unsupported NIF version {version:#010x}")]
    UnsupportedVersion {
        /// Version read from the NIF header.
        version: u32,
    },

    /// The endian flag is not the little-endian value.
    #[error("unsupported NIF endian flag {flag}")]
    UnsupportedEndian {
        /// Flag value that failed validation.
        flag: u8,
    },

    /// The user version is not the Fallout 3/New Vegas value.
    #[error("unsupported NIF user version {version}")]
    UnsupportedUserVersion {
        /// The stored user version.
        version: u32,
    },

    /// The Bethesda stream version is outside the supported range.
    #[error("unsupported NIF stream version {version}")]
    UnsupportedBsVersion {
        /// The stored stream version.
        version: u32,
    },

    /// A name is not valid UTF-8.
    #[error("NIF text at offset {offset} is not valid UTF-8")]
    InvalidText {
        /// Absolute byte offset.
        offset: usize,
    },

    /// A block type index is outside the type table.
    #[error("block type index {index} is outside the type table")]
    InvalidBlockType {
        /// The masked type index.
        index: u16,
    },

    /// Scene traversal nested too deeply.
    #[error("scene nesting is too deep at depth {depth}")]
    SceneTooDeep {
        /// The depth that tripped the limit.
        depth: usize,
    },

    /// A block reference is outside the block table.
    #[error("block reference {index} is outside the block table")]
    InvalidReference {
        /// Block index copied from the failing reference.
        ///
        /// The value is out of range for the block table stored in the file.
        index: u32,
    },

    /// A string index is outside the string table.
    #[error("string index {index} is outside the string table")]
    InvalidString {
        /// String-table index copied from the failing name reference.
        ///
        /// The value is out of range for the string table stored in the file.
        index: u32,
    },

    /// A footer root index is outside the block table.
    #[error("root index {index} is outside the block table")]
    InvalidRoot {
        /// The stored root index.
        index: u32,
    },
}

/// A result with the NIF error.
pub type Result<T> = std::result::Result<T, NifError>;
