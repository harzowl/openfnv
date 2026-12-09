//! Typed NIF errors and recoverable warnings.

use thiserror::Error;

use super::types::BlockId;

/// The result type used by the NIF reader.
pub type Result<T> = std::result::Result<T, NifError>;

/// A structural problem in a NIF file.
///
/// Offsets are byte offsets into the file. Unknown blocks, missing shape data,
/// and bad references are warnings instead; see [`NifWarning`].
#[derive(Debug, Error)]
pub enum NifError {
    /// A read ran past the end of the file or an enclosing block.
    #[error("unexpected end of NIF data at offset {offset}")]
    UnexpectedEof {
        /// Byte offset where the read started.
        offset: usize,
    },

    /// The first line is not a Gamebryo header.
    #[error("invalid NIF header at offset {offset}: missing the File Format line")]
    InvalidHeaderLine {
        /// Byte offset of the first line.
        offset: usize,
    },

    /// The file version is not 20.2.0.7.
    #[error("unsupported NIF version {version:#010x} at offset {offset}")]
    UnsupportedVersion {
        /// The version word from the header.
        version: u32,

        /// Byte offset of the version word.
        offset: usize,
    },

    /// The file uses big-endian numbers.
    #[error("unsupported NIF endian flag {endian} at offset {offset}")]
    UnsupportedEndian {
        /// The endian flag from the header.
        endian: u8,

        /// Byte offset of the endian flag.
        offset: usize,
    },

    /// The user version is not the Fallout 3/New Vegas value.
    #[error("unsupported NIF user version {version} at offset {offset}")]
    UnsupportedUserVersion {
        /// The user version from the header.
        version: u32,

        /// Byte offset of the user version.
        offset: usize,
    },

    /// The Bethesda stream version is outside the supported range.
    #[error("unsupported NIF BS version {version} at offset {offset}; expected 21..=34")]
    UnsupportedBsVersion {
        /// The BS version from the header.
        version: u32,

        /// Byte offset of the BS version.
        offset: usize,
    },

    /// A block type index does not name a type in the header table.
    #[error("block type index {index} at offset {offset} exceeds {count} type names")]
    BlockTypeIndexOutOfRange {
        /// The masked type index.
        index: u16,

        /// Number of names in the type table.
        count: usize,

        /// Byte offset of the type index.
        offset: usize,
    },

    /// A block body claims bytes past the end of the file.
    #[error("block {block:?} at offset {offset} claims {size} bytes past the file")]
    BlockOverrun {
        /// The block that overflowed.
        block: BlockId,

        /// Byte offset of the block body.
        offset: usize,

        /// The claimed body size.
        size: u32,
    },

    /// A string claims bytes past the end of the file.
    #[error("string at offset {offset} claims {size} bytes past the file")]
    StringOverrun {
        /// Byte offset of the string length.
        offset: usize,

        /// The claimed string length.
        size: u32,
    },

    /// A required block body is absent from the table.
    #[error("block {block:?} is missing from the block table")]
    MissingBlock {
        /// The missing block.
        block: BlockId,
    },
}

/// A recoverable problem that leaves the rest of the scene usable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NifWarning {
    /// A block type has no parser and was skipped.
    UnknownBlock {
        /// The skipped block.
        block: BlockId,

        /// The class name from the header table.
        type_name: String,

        /// Byte offset of the block body.
        offset: usize,
    },

    /// A reference points outside the block table or at the wrong block kind.
    InvalidReference {
        /// The block that contains the reference.
        source: BlockId,

        /// The referenced block index.
        reference: BlockId,

        /// Byte offset of the block body.
        offset: usize,
    },

    /// A shape has no geometry-data reference.
    MissingShapeData {
        /// The shape block.
        shape: BlockId,

        /// Byte offset of the shape body.
        offset: usize,
    },

    /// A shape references a data block with no usable geometry.
    InvalidShapeData {
        /// The shape block.
        shape: BlockId,

        /// The referenced data block.
        data: BlockId,

        /// Byte offset of the shape body.
        offset: usize,
    },

    /// A shape's geometry has no vertices or triangles.
    EmptyGeometry {
        /// The shape block.
        shape: BlockId,

        /// The referenced data block.
        data: BlockId,
    },

    /// A footer root is not a node or shape.
    InvalidRoot {
        /// The referenced block index.
        reference: BlockId,

        /// Byte offset of the footer.
        offset: usize,
    },
}
