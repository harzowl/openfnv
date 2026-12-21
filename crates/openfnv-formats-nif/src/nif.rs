//! The NIF container: header, block index, strings and roots.

use std::path::Path;
use std::sync::Arc;

use crate::block::BlockKind;
use crate::cursor::{Cursor, LENGTH_PREFIX_BYTES};
use crate::error::{NifError, Result};

/// The only supported numeric version, 20.2.0.7.
const VERSION: u32 = 0x1402_0007;

/// The Fallout 3/New Vegas user version.
const USER_VERSION: u32 = 11;

/// The oldest accepted Bethesda stream version.
const MIN_STREAM_VERSION: u32 = 21;

/// The newest accepted Bethesda stream version.
const MAX_STREAM_VERSION: u32 = 34;

/// Header byte that marks little-endian NIF data.
const LITTLE_ENDIAN: u8 = 1;

/// The block-type skip flag.
const SKIP_FLAG: u16 = 0x8000;

/// Mask that strips the skip bit from a block-type table index.
///
/// `Nif::block_type` applies this mask before indexing the type table so the
/// high `SKIP_FLAG` bit never changes the lookup.
const TYPE_MASK: u16 = 0x7fff;

/// Bytes in one `u16` block-type index in the per-block index table.
const BLOCK_TYPE_INDEX_BYTES: usize = 2;

/// Bytes in one `u32` body-size word in the per-block size table.
const BLOCK_SIZE_BYTES: usize = 4;

/// Bytes in one `u32` group-size word before the block bodies.
const GROUP_SIZE_BYTES: usize = 4;

/// Bytes in one `u32` footer root block index.
const ROOT_INDEX_BYTES: usize = 4;

/// One indexed NIF block with its type and body range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    /// Masked block-type index.
    type_index: u16,

    /// Whether the engine should not instantiate this block.
    skipped: bool,

    /// Absolute offset of the block body.
    offset: usize,

    /// Block body size.
    size: usize,
}

impl Block {
    /// Index into [`Nif::block_types`] after masking the skip bit.
    #[must_use]
    pub const fn type_index(self) -> u16 {
        self.type_index
    }

    /// Whether the `0x8000` type-index bit was set; such blocks are not
    /// instantiated by the engine.
    #[must_use]
    pub const fn skipped(self) -> bool {
        self.skipped
    }

    /// Absolute offset of the body; type and size live in the tables that
    /// precede the bodies.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// Body size from the size table, used to skip unparsed blocks.
    #[must_use]
    pub const fn size(self) -> usize {
        self.size
    }
}

/// A parsed NIF container.
pub struct Nif {
    /// Numeric version; only `0x14020007` (20.2.0.7) is accepted.
    version: u32,

    /// User version; 11 marks Fallout 3/New Vegas content.
    user_version: u32,

    /// Bethesda stream version; retail files use 34.
    bs_version: u32,

    /// Type names indexed by each block's type index.
    block_types: Vec<String>,

    /// Fixed-string table; body names are `u32` indices into it.
    strings: Vec<String>,

    /// Blocks in body order.
    blocks: Vec<Block>,

    /// Footer root block indices; block zero need not be a root.
    roots: Vec<usize>,

    /// Whole file, retained so bodies can borrow slices and shared readers do not copy it.
    bytes: Arc<[u8]>,
}

impl Nif {
    /// Reads the file into memory; block bodies are borrowed from the retained
    /// bytes.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_bytes(read_file(path.as_ref())?)
    }

    /// Validates the header, skips the script blocks and indexes bodies by the
    /// size table.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::from_shared_bytes(bytes)
    }

    /// Validates a shared byte buffer without copying it into the NIF owner.
    ///
    /// The cache hands out shared asset buffers, so scene and collision readers
    /// can retain the same bytes while indexing bodies by range.
    pub fn from_shared_bytes(bytes: impl Into<Arc<[u8]>>) -> Result<Self> {
        let bytes = bytes.into();
        let line_end = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or(NifError::MissingFormatLine)?;
        let line = bytes.get(..=line_end).unwrap_or_default();

        if !line
            .windows(b"File Format".len())
            .any(|window| window == b"File Format")
        {
            return Err(NifError::MissingFormatLine);
        }

        let mut cursor = Cursor::with_offset(&bytes[..], line_end + 1);
        let version = cursor.u32()?;
        let endian = cursor.u8()?;
        let user_version = cursor.u32()?;
        let block_count = cursor.u32()?;
        let bs_version = cursor.u32()?;

        validate(version, endian, user_version, bs_version)?;
        skip_script(&mut cursor)?;
        skip_script(&mut cursor)?;
        skip_script(&mut cursor)?;

        let type_count = usize::from(cursor.u16()?);
        cursor.ensure_count(type_count, LENGTH_PREFIX_BYTES)?;

        let mut block_types = Vec::with_capacity(type_count);

        for _ in 0..type_count {
            let encoded = cursor.string_u32()?;
            block_types.push(decode_text(encoded.bytes, encoded.prefix_offset)?);
        }

        let block_count = block_count as usize;
        cursor.ensure_count(block_count, BLOCK_TYPE_INDEX_BYTES)?;

        let mut type_indices = Vec::with_capacity(block_count);

        for _ in 0..block_count {
            type_indices.push(cursor.u16()?);
        }

        cursor.ensure_count(block_count, BLOCK_SIZE_BYTES)?;

        let mut sizes = Vec::with_capacity(block_count);

        for _ in 0..block_count {
            sizes.push(cursor.u32()?);
        }

        let string_count = cursor.u32()? as usize;
        let _max_string_length = cursor.u32()?;
        cursor.ensure_count(string_count, LENGTH_PREFIX_BYTES)?;

        let mut strings = Vec::with_capacity(string_count);

        for _ in 0..string_count {
            let encoded = cursor.string_u32()?;
            strings.push(decode_text(encoded.bytes, encoded.prefix_offset)?);
        }

        let group_count = cursor.u32()? as usize;
        cursor.ensure_count(group_count, GROUP_SIZE_BYTES)?;

        for _ in 0..group_count {
            let _group_size = cursor.u32()?;
        }

        let mut blocks = Vec::with_capacity(block_count);

        for (index, size) in type_indices.into_iter().zip(sizes) {
            let type_index = index & TYPE_MASK;

            if usize::from(type_index) >= block_types.len() {
                return Err(NifError::InvalidBlockType { index: type_index });
            }

            let size = usize::try_from(size).map_err(|_| NifError::UnexpectedEof {
                offset: cursor.offset(),
            })?;
            let offset = cursor.offset();
            let _body = cursor.take(size)?;

            blocks.push(Block {
                type_index,
                skipped: index & SKIP_FLAG != 0,
                offset,
                size,
            });
        }

        let root_count = cursor.u32()? as usize;
        cursor.ensure_count(root_count, ROOT_INDEX_BYTES)?;

        let mut roots = Vec::with_capacity(root_count);

        for _ in 0..root_count {
            let root = cursor.u32()?;

            if root as usize >= blocks.len() {
                return Err(NifError::InvalidRoot { index: root });
            }

            roots.push(root as usize);
        }

        Ok(Self {
            version,
            user_version,
            bs_version,
            block_types,
            strings,
            blocks,
            roots,
            bytes,
        })
    }

    /// Encoded version, always `0x14020007` after parsing.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Bethesda user version; only 11 (Fallout 3/New Vegas) is accepted.
    #[must_use]
    pub const fn user_version(&self) -> u32 {
        self.user_version
    }

    /// Accepted range is 21 through 34.
    #[must_use]
    pub const fn bs_version(&self) -> u32 {
        self.bs_version
    }

    /// Type table in file order, indexed by [`Block::type_index`].
    #[must_use]
    pub fn block_types(&self) -> &[String] {
        &self.block_types
    }

    /// Strings in file order; block bodies refer to them by `u32` index.
    #[must_use]
    pub fn strings(&self) -> &[String] {
        &self.strings
    }

    /// Blocks in file order, with body offsets into the retained bytes.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Root block indices from the footer, used by scene traversal.
    #[must_use]
    pub fn roots(&self) -> &[usize] {
        &self.roots
    }

    /// Looks the masked type index up in the type table; always `Some` for
    /// blocks produced by this reader.
    #[must_use]
    pub fn block_type(&self, block: Block) -> Option<&str> {
        self.block_types
            .get(usize::from(block.type_index()))
            .map(String::as_str)
    }

    /// Resolves the block's type name to the canonical taxonomy variant.
    ///
    /// Returns `None` when the type name is absent from [`BlockKind`]; callers
    /// that must distinguish unknown types from known-but-ignored blocks use
    /// this lookup instead of comparing raw names.
    #[must_use]
    pub fn block_kind(&self, block: Block) -> Option<BlockKind> {
        self.block_type(block).and_then(BlockKind::from_name)
    }

    /// Borrows the size-table range from the retained file bytes.
    #[must_use]
    pub fn block_body(&self, block: Block) -> &[u8] {
        self.bytes
            .get(block.offset()..block.offset() + block.size())
            .unwrap_or_default()
    }
}

/// Reads a NIF file into memory; the container indexes bodies from these bytes.
fn read_file(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| NifError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Rejects another version, big-endian flag, user version or stream version.
fn validate(version: u32, endian: u8, user_version: u32, bs_version: u32) -> Result<()> {
    if version != VERSION {
        return Err(NifError::UnsupportedVersion { version });
    }

    if endian != LITTLE_ENDIAN {
        return Err(NifError::UnsupportedEndian { flag: endian });
    }

    if user_version != USER_VERSION {
        return Err(NifError::UnsupportedUserVersion {
            version: user_version,
        });
    }

    if !(MIN_STREAM_VERSION..=MAX_STREAM_VERSION).contains(&bs_version) {
        return Err(NifError::UnsupportedBsVersion {
            version: bs_version,
        });
    }

    Ok(())
}

/// Skips one `u8`-length string: author, process script or export script, in
/// that order.
fn skip_script(cursor: &mut Cursor<'_>) -> Result<()> {
    let _ = cursor.string_u8()?;

    Ok(())
}

/// Decodes a name, trimming trailing NULs.
pub(crate) fn decode_text(bytes: &[u8], offset: usize) -> Result<String> {
    let end = bytes
        .iter()
        .rposition(|byte| *byte != 0)
        .map_or(0, |index| index + 1);
    let raw = bytes.get(..end).unwrap_or_default();

    std::str::from_utf8(raw)
        .map(str::to_owned)
        .map_err(|_| NifError::InvalidText { offset })
}
