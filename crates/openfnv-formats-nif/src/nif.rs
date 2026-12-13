//! The NIF container: header, block index, strings and roots.

use std::path::Path;

use crate::cursor::Cursor;
use crate::error::{NifError, Result};

/// The only supported numeric version, 20.2.0.7.
const VERSION: u32 = 0x1402_0007;

/// The Fallout 3/New Vegas user version.
const USER_VERSION: u32 = 11;

/// The oldest accepted Bethesda stream version.
const MIN_STREAM_VERSION: u32 = 21;

/// The newest accepted Bethesda stream version.
const MAX_STREAM_VERSION: u32 = 34;

/// The little-endian marker.
const LITTLE_ENDIAN: u8 = 1;

/// The block-type skip flag.
const SKIP_FLAG: u16 = 0x8000;

/// The mask for the block-type index.
const TYPE_MASK: u16 = 0x7fff;

/// One indexed block.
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
    /// Returns the block-type index.
    #[must_use]
    pub const fn type_index(self) -> u16 {
        self.type_index
    }

    /// Returns whether the block is marked as skipped.
    #[must_use]
    pub const fn skipped(self) -> bool {
        self.skipped
    }

    /// Returns the absolute body offset.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// Returns the body size.
    #[must_use]
    pub const fn size(self) -> usize {
        self.size
    }
}

/// A parsed NIF container.
pub struct Nif {
    /// Numeric version.
    version: u32,

    /// User version.
    user_version: u32,

    /// Bethesda stream version.
    bs_version: u32,

    /// Block type names.
    block_types: Vec<String>,

    /// Fixed-string table.
    strings: Vec<String>,

    /// Indexed blocks.
    blocks: Vec<Block>,

    /// Footer root block indices.
    roots: Vec<usize>,

    /// Whole file.
    bytes: Vec<u8>,
}

impl Nif {
    /// Opens a NIF from a file.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_bytes(read_file(path.as_ref())?)
    }

    /// Parses a NIF from its bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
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

        let mut cursor = Cursor::new(&bytes, line_end + 1);
        let version = cursor.u32()?;
        let endian = cursor.u8()?;
        let user_version = cursor.u32()?;
        let block_count = cursor.u32()?;
        let bs_version = cursor.u32()?;

        validate(version, endian, user_version, bs_version)?;
        skip_script(&mut cursor)?;
        skip_script(&mut cursor)?;
        skip_script(&mut cursor)?;

        let type_count = cursor.u16()?;
        let mut block_types = Vec::with_capacity(usize::from(type_count));

        for _ in 0..type_count {
            let (raw, offset) = cursor.string_u32()?;
            block_types.push(decode_text(raw, offset)?);
        }

        let mut type_indices = Vec::with_capacity(block_count as usize);
        let mut sizes = Vec::with_capacity(block_count as usize);

        for _ in 0..block_count {
            type_indices.push(cursor.u16()?);
        }

        for _ in 0..block_count {
            sizes.push(cursor.u32()?);
        }

        let string_count = cursor.u32()?;
        let _max_string_length = cursor.u32()?;
        let mut strings = Vec::with_capacity(string_count as usize);

        for _ in 0..string_count {
            let (raw, offset) = cursor.string_u32()?;
            strings.push(decode_text(raw, offset)?);
        }

        let group_count = cursor.u32()?;

        for _ in 0..group_count {
            let _group_size = cursor.u32()?;
        }

        let mut blocks = Vec::with_capacity(block_count as usize);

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

        let root_count = cursor.u32()?;
        let mut roots = Vec::with_capacity(root_count as usize);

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

    /// Returns the numeric version.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Returns the user version.
    #[must_use]
    pub const fn user_version(&self) -> u32 {
        self.user_version
    }

    /// Returns the Bethesda stream version.
    #[must_use]
    pub const fn bs_version(&self) -> u32 {
        self.bs_version
    }

    /// Returns the block type names.
    #[must_use]
    pub fn block_types(&self) -> &[String] {
        &self.block_types
    }

    /// Returns the fixed-string table.
    #[must_use]
    pub fn strings(&self) -> &[String] {
        &self.strings
    }

    /// Returns the indexed blocks.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Returns the footer roots.
    #[must_use]
    pub fn roots(&self) -> &[usize] {
        &self.roots
    }

    /// Returns the type name for a block.
    #[must_use]
    pub fn block_type(&self, block: Block) -> Option<&str> {
        self.block_types
            .get(usize::from(block.type_index()))
            .map(String::as_str)
    }

    /// Returns the body bytes for a block.
    #[must_use]
    pub fn block_body(&self, block: Block) -> &[u8] {
        self.bytes
            .get(block.offset()..block.offset() + block.size())
            .unwrap_or_default()
    }
}

/// Reads a NIF file into memory.
fn read_file(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| NifError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Validates the fixed header fields.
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

/// Skips one `u8`-length script string.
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
