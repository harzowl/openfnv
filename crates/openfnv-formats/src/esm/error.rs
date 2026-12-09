//! Typed errors raised while opening a plugin.

use thiserror::Error;

use super::signature::Signature;

/// The result type used by the ESM reader.
pub type Result<T> = std::result::Result<T, FormatError>;

/// A structural problem in a plugin file.
///
/// Offsets are byte offsets into the plugin. A bad header, size, or subrecord
/// is an error; an unknown signature is not.
#[derive(Debug, Error)]
pub enum FormatError {
    /// A read ran past the end of the file or its enclosing structure.
    #[error("unexpected end of data at offset {offset}")]
    UnexpectedEof {
        /// Byte offset where the read started.
        offset: usize,
    },

    /// The first record is not the `TES4` plugin header.
    #[error("expected TES4 at offset 0, found {signature}")]
    MissingHeader {
        /// The signature found instead.
        signature: Signature,
    },

    /// A record claims more data than the file or its parent group holds.
    #[error("record at offset {offset} claims {size} data bytes past its parent")]
    RecordOverrun {
        /// Byte offset of the record header.
        offset: usize,

        /// The claimed data size.
        size: u32,
    },

    /// A group is too small to contain its own header.
    #[error("group at offset {offset} is {size} bytes, smaller than its 24-byte header")]
    GroupTooSmall {
        /// Byte offset of the group header.
        offset: usize,

        /// The claimed group size.
        size: u32,
    },

    /// A group claims a size past its parent or the file.
    #[error("group at offset {offset} claims {size} bytes past its parent")]
    GroupOverrun {
        /// Byte offset of the group header.
        offset: usize,

        /// The claimed group size.
        size: u32,
    },

    /// Groups nest deeper than the reader allows.
    #[error("group nesting exceeds {limit} levels at offset {offset}")]
    GroupDepthExceeded {
        /// Byte offset of the group that exceeded the limit.
        offset: usize,

        /// The nesting limit.
        limit: usize,
    },

    /// The group type is outside the documented set.
    #[error("unknown group type {kind} at offset {offset}")]
    UnknownGroupType {
        /// Byte offset of the group header.
        offset: usize,

        /// The raw group type.
        kind: i32,
    },

    /// The `TES4` record itself is compressed, which the format does not allow.
    #[error("TES4 header record is compressed")]
    CompressedHeader,

    /// The plugin header record has no `HEDR` subrecord.
    #[error("TES4 header has no HEDR subrecord")]
    MissingHeaderData,

    /// The plugin version is newer than the reader supports.
    #[error("plugin version {version} is newer than 1.34")]
    UnsupportedVersion {
        /// The version read from `HEDR`.
        version: f32,
    },

    /// The plugin uses external string tables, which are not implemented.
    #[error("localized plugins are not supported yet")]
    UnsupportedLocalized,

    /// A compressed record declares an unreasonable decompressed size.
    #[error("record at offset {offset} declares {size} decompressed bytes, limit is {limit}")]
    DecompressedSizeTooLarge {
        /// Byte offset of the record header.
        offset: usize,

        /// The declared decompressed size.
        size: u32,

        /// The reader's cap.
        limit: usize,
    },

    /// A compressed record did not produce exactly its declared size.
    #[error("record at offset {offset} inflated to {actual} bytes, expected {expected}")]
    DecompressedSizeMismatch {
        /// Byte offset of the record header.
        offset: usize,

        /// The declared decompressed size.
        expected: u32,

        /// The size actually produced.
        actual: usize,
    },

    /// A zlib stream is corrupt.
    #[error("record at offset {offset} has a bad zlib stream")]
    BadCompression {
        /// Byte offset of the record header.
        offset: usize,

        /// The underlying inflate error.
        #[source]
        source: std::io::Error,
    },

    /// A subrecord header is cut off.
    #[error("truncated subrecord header at offset {offset}")]
    TruncatedSubrecord {
        /// Byte offset where the header started.
        offset: usize,
    },

    /// A subrecord claims more data than its record holds.
    #[error("subrecord {signature} at offset {offset} extends past its record")]
    SubrecordOverrun {
        /// Byte offset of the subrecord header.
        offset: usize,

        /// The subrecord signature.
        signature: Signature,
    },

    /// An `XXXX` subrecord does not carry a four-byte size.
    #[error("XXXX at offset {offset} has {size} data bytes, expected 4")]
    InvalidExtendedSize {
        /// Byte offset of the `XXXX` header.
        offset: usize,

        /// The declared size of the `XXXX` data.
        size: u16,
    },

    /// A typed field is shorter than its fixed layout requires.
    #[error("field {signature} at offset {offset} is {actual} bytes, expected at least {expected}")]
    FieldTooShort {
        /// Byte offset of the subrecord header.
        offset: usize,

        /// The subrecord signature.
        signature: Signature,

        /// The minimum size required.
        expected: usize,

        /// The actual size.
        actual: usize,
    },

    /// A load order lists the same plugin twice.
    #[error("plugin {name:?} appears more than once in the load order")]
    DuplicatePlugin {
        /// The plugin filename.
        name: String,
    },

    /// A master is not present in the load order.
    #[error("master {name:?} is missing from the load order")]
    MissingMaster {
        /// The missing master filename.
        name: String,
    },

    /// A master appears after the plugin that depends on it.
    #[error("master {name:?} appears after a plugin that depends on it")]
    MasterAfterDependent {
        /// The misplaced master filename.
        name: String,
    },

    /// The load order has more entries than a FormID can address.
    #[error("load order has {count} plugins, limit is {limit}")]
    TooManyPlugins {
        /// The number supplied.
        count: usize,

        /// The maximum.
        limit: usize,
    },

    /// A plugin was resolved against a load order that does not contain it.
    #[error("plugin {name:?} is not in the load order")]
    PluginNotInLoadOrder {
        /// The plugin filename.
        name: String,
    },

    /// A file-local FormID points outside its plugin's master list.
    #[error("FormID {form_id:?} in {plugin:?} has no matching plugin index")]
    UnresolvableFormId {
        /// The file-local ID.
        form_id: crate::FormId,

        /// The plugin that contains it.
        plugin: String,
    },
}
