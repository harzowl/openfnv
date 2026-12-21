//! Errors returned by the plugin reader.

use std::io;
use std::path::PathBuf;

use crate::plugin::name::PluginName;
use crate::record::offset::ByteIndex;
use crate::record::signature::Signature;

/// A plugin could not be read or interpreted.
#[derive(Debug, thiserror::Error)]
pub enum EsmError {
    /// Reading the plugin file failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Plugin file that failed; used in the diagnostic.
        path: PathBuf,

        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// Listing the game data directory failed.
    #[error("cannot read the game data directory: {source}")]
    Directory {
        /// Underlying directory I/O error.
        #[source]
        source: io::Error,
    },

    /// A field runs past the end of its buffer.
    #[error("unexpected end of data at offset {offset}")]
    UnexpectedEof {
        /// Byte offset where reading failed.
        offset: usize,
    },

    /// A NUL-terminated string has no terminator.
    #[error("missing NUL terminator at offset {offset}")]
    MissingNul {
        /// Byte offset where the string starts.
        offset: usize,
    },

    /// The file does not start with a `TES4` header record.
    #[error("missing TES4 header record, found {signature}")]
    MissingHeader {
        /// Signature found at offset zero.
        signature: Signature,
    },

    /// The top-level `TES4` header record is compressed.
    ///
    /// The reader needs the `HEDR` fields before it can interpret record flags
    /// on the header itself, so a compressed header is rejected.
    #[error("the TES4 header record is compressed")]
    CompressedHeader,

    /// The plugin uses localized string tables.
    #[error("localized plugins are not supported yet")]
    LocalizedUnsupported,

    /// The plugin claims a version newer than the engine supports.
    #[error("plugin version {version} is newer than the supported 1.34")]
    VersionTooHigh {
        /// `HEDR` version that did not match a supported record layout.
        version: f32,
    },

    /// A `DATA` subrecord has no preceding `MAST`.
    #[error("DATA at offset {offset} has no preceding MAST")]
    MasterDataWithoutMaster {
        /// Byte offset checked in the `DATA` header.
        offset: usize,
    },

    /// The `TES4` header has no `HEDR` subrecord.
    #[error("the TES4 header has no HEDR subrecord")]
    MissingHedr,

    /// A record extends past its container.
    #[error("record at offset {offset} with size {size} runs past its container")]
    RecordOverrun {
        /// Record header offset.
        offset: usize,

        /// Declared data size.
        size: u32,
    },

    /// A group extends past its container.
    #[error("group at offset {offset} with size {size} runs past its container")]
    GroupOverrun {
        /// Group header offset.
        offset: usize,

        /// Declared group size.
        size: u32,
    },

    /// A group is smaller than its 24-byte header.
    #[error("group at offset {offset} is smaller than its header")]
    GroupTooSmall {
        /// Group header offset.
        offset: usize,
    },

    /// A group type is outside the documented set.
    #[error("unknown group type {kind} at offset {offset}")]
    UnknownGroupType {
        /// Group header offset.
        offset: usize,

        /// Raw group type word carried by the group header.
        ///
        /// Supported values are the documented `GroupKind` codes; any other
        /// value is reported with this raw code.
        kind: i32,
    },

    /// Groups nest deeper than the reader allows.
    #[error("group nesting is too deep at offset {offset}")]
    NestingTooDeep {
        /// Group header offset.
        offset: usize,
    },

    /// A subrecord header is truncated.
    #[error("truncated subrecord header at offset {offset}")]
    TruncatedSubrecord {
        /// Subrecord header offset.
        offset: usize,
    },

    /// A subrecord payload runs past the record data.
    #[error("subrecord {signature} at offset {offset} runs past the record")]
    SubrecordOverrun {
        /// Subrecord header offset.
        offset: ByteIndex,

        /// Subrecord signature involved in the failure.
        signature: Signature,
    },

    /// An `XXXX` subrecord does not carry a four-byte size.
    #[error("XXXX at offset {offset} carries {size} bytes, expected 4")]
    InvalidExtendedSize {
        /// Byte offset checked in the `XXXX` header.
        offset: usize,

        /// Declared `XXXX` data size.
        size: u16,
    },

    /// A compressed record is not a valid zlib stream.
    #[error("cannot decompress the record at offset {offset}: {source}")]
    Decompression {
        /// Record header offset.
        offset: usize,

        /// Underlying zlib error.
        #[source]
        source: io::Error,
    },

    /// A compressed record expands to the wrong size.
    #[error("record at offset {offset} expands to {actual} bytes, expected {expected}")]
    DecompressedSizeMismatch {
        /// Record header offset.
        offset: usize,

        /// Declared uncompressed size.
        expected: u32,

        /// Actual output size.
        actual: usize,
    },

    /// A declared master is not in the load order.
    #[error("missing master plugin: {name}")]
    MissingMaster {
        /// Master filename.
        name: String,
    },

    /// The plugin itself is not in the load order.
    #[error("plugin is not in the load order: {name}")]
    PluginNotInLoadOrder {
        /// Plugin filename.
        name: String,
    },

    /// A file-local FormID cannot be mapped into the load order.
    #[error("cannot resolve FormID {form_id:?} in {plugin}")]
    UnresolvableFormId {
        /// The file-local FormID.
        form_id: openfnv_core::FormId,

        /// Plugin filename that failed the load-order check.
        plugin: PluginName,
    },

    /// The load order exceeds what a FormID high byte can address.
    #[error("load order has {count} plugins, limit {limit}")]
    TooManyPlugins {
        /// Number of plugins.
        count: usize,

        /// Maximum supported count.
        limit: usize,
    },

    /// The same plugin name appears twice.
    #[error("duplicate plugin in load order: {name}")]
    DuplicatePlugin {
        /// Plugin filename.
        name: String,
    },
}

impl EsmError {
    /// Creates a record-overrun error at the start of the record.
    #[must_use]
    pub(crate) const fn record_overrun_at_start(size: u32) -> Self {
        Self::RecordOverrun { offset: 0, size }
    }
}

/// Result alias so signatures carry only the format-specific error.
pub type Result<T> = std::result::Result<T, EsmError>;
