//! The reusable block table: type names, sizes, strings, roots, and raw bodies.

use super::block::{BlockType, BlockTypeIndex};
use super::error::{NifError, Result};
use super::header::{HeaderPrefix, NifHeader};
use super::reader::Cursor;
use super::types::BlockId;

/// Size of one object-group size entry.
const GROUP_SIZE_BYTES: usize = 4;

/// One block as stored in the file, with its body still unparsed.
#[derive(Debug, Clone, Copy)]
pub struct RawBlock<'a> {
    /// The block index.
    pub id: BlockId,

    /// The resolved block type.
    pub kind: BlockType,

    /// The class name from the header type table.
    pub type_name: &'a str,

    /// The raw body bytes.
    pub body: &'a [u8],

    /// The body size from the header size table.
    pub size: u32,

    /// Byte offset of the body in the file.
    pub offset: usize,

    /// Whether the type-index skip bit was set.
    pub skipped: bool,
}

/// The header table plus every raw block body.
///
/// This layer does not interpret geometry. A caller that only needs collision
/// or another block family can read [`BlockTable::raw_blocks`] and skip the
/// scene builder entirely.
#[derive(Debug)]
pub struct BlockTable {
    bytes: Vec<u8>,
    type_names: Vec<String>,
    fixed_strings: Vec<String>,
    blocks: Vec<BlockRecord>,
    roots: Vec<BlockId>,
}

/// One indexed block body.
#[derive(Debug, Clone, Copy)]
struct BlockRecord {
    id: BlockId,
    type_index: BlockTypeIndex,
    kind: BlockType,
    offset: usize,
    size: u32,
}

/// Everything read from the header and table in one pass.
struct ParsedTable {
    header: NifHeader,
    type_names: Vec<String>,
    fixed_strings: Vec<String>,
    blocks: Vec<BlockRecord>,
    roots: Vec<BlockId>,
}

impl BlockTable {
    /// Reads the header and block table, leaving block bodies raw.
    ///
    /// This is the entry point for a reader that only needs one block family.
    /// Use [`BlockTable::raw_blocks`] to find bodies by class name.
    pub fn open(bytes: Vec<u8>) -> Result<(NifHeader, Self)> {
        let parsed = {
            let mut cursor = Cursor::new(&bytes, 0);
            read_table(&bytes, &mut cursor)?
        };

        let table = Self {
            bytes,
            type_names: parsed.type_names,
            fixed_strings: parsed.fixed_strings,
            blocks: parsed.blocks,
            roots: parsed.roots,
        };

        Ok((parsed.header, table))
    }

    /// Returns the number of blocks.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// Returns whether a block ID is inside the table.
    #[must_use]
    pub fn contains(&self, id: BlockId) -> bool {
        (id.raw() as usize) < self.blocks.len()
    }

    /// Returns the resolved type for a block.
    #[must_use]
    pub fn block_type(&self, id: BlockId) -> Option<BlockType> {
        self.record(id).map(|record| record.kind)
    }

    /// Returns the class name for a block.
    #[must_use]
    pub fn type_name(&self, id: BlockId) -> Option<&str> {
        let record = self.record(id)?;
        self.type_names
            .get(record.type_index.index())
            .map(String::as_str)
    }

    /// Returns the declared body size for a block.
    #[must_use]
    pub fn block_size(&self, id: BlockId) -> Option<u32> {
        self.record(id).map(|record| record.size)
    }

    /// Returns the byte offset of a block body.
    #[must_use]
    pub fn block_offset(&self, id: BlockId) -> Option<usize> {
        self.record(id).map(|record| record.offset)
    }

    /// Returns the raw body bytes for a block.
    #[must_use]
    pub fn raw_body(&self, id: BlockId) -> Option<&[u8]> {
        let record = self.record(id)?;
        let start = record.offset;
        let end = start + record.size as usize;

        self.bytes.get(start..end)
    }

    /// Iterates over every block in file order.
    pub fn raw_blocks(&self) -> impl Iterator<Item = RawBlock<'_>> {
        self.blocks.iter().map(|record| self.raw(record))
    }

    /// Iterates over raw blocks whose class name equals `name`.
    ///
    /// The collision reader uses this to find `bhk*` and `hk*` bodies without
    /// a second parse of the header.
    pub fn raw_blocks_named<'a>(
        &'a self,
        name: &'a str,
    ) -> impl Iterator<Item = RawBlock<'a>> + 'a {
        self.raw_blocks()
            .filter(move |block| block.type_name == name)
    }

    /// Returns the footer roots in file order.
    #[must_use]
    pub fn roots(&self) -> &[BlockId] {
        &self.roots
    }

    /// Returns every class name in header order.
    #[must_use]
    pub fn type_names(&self) -> &[String] {
        &self.type_names
    }

    /// Returns every fixed string in header order.
    #[must_use]
    pub fn fixed_strings(&self) -> &[String] {
        &self.fixed_strings
    }

    /// Resolves a fixed-string index, returning `None` for null or bad indices.
    #[must_use]
    pub fn fixed_string(&self, index: Option<u32>) -> Option<&str> {
        let index = index?;

        self.fixed_strings.get(index as usize).map(String::as_str)
    }

    /// Returns one block record.
    fn record(&self, id: BlockId) -> Option<&BlockRecord> {
        self.blocks.get(id.raw() as usize)
    }

    /// Builds the public view of one block record.
    fn raw<'a>(&'a self, record: &'a BlockRecord) -> RawBlock<'a> {
        let type_name = self
            .type_names
            .get(record.type_index.index())
            .map_or("", String::as_str);
        let body = self
            .bytes
            .get(record.offset..record.offset + record.size as usize)
            .unwrap_or(&[]);

        RawBlock {
            id: record.id,
            kind: record.kind,
            type_name,
            body,
            size: record.size,
            offset: record.offset,
            skipped: record.type_index.is_skipped(),
        }
    }
}

/// Reads the header, type table, string table, block spans, and footer.
fn read_table(bytes: &[u8], cursor: &mut Cursor<'_>) -> Result<ParsedTable> {
    let prefix = HeaderPrefix::parse(cursor)?;
    let type_names = read_type_names(cursor, prefix.block_type_count)?;
    let type_indices = read_type_indices(cursor, prefix.block_count)?;
    let sizes = read_sizes(cursor, prefix.block_count)?;

    let string_count = cursor.read_u32()?;
    let max_length = cursor.read_u32()?;
    let fixed_strings = read_fixed_strings(cursor, string_count)?;
    skip_groups(cursor)?;

    let header = NifHeader::from_prefix(prefix, string_count, max_length);
    let body_start = cursor.position();
    let blocks = index_blocks(bytes, &type_names, &type_indices, &sizes, body_start)?;
    let roots = read_roots(bytes, blocks.last(), body_start)?;

    Ok(ParsedTable {
        header,
        type_names,
        fixed_strings,
        blocks,
        roots,
    })
}

/// Reads the header's block type names.
fn read_type_names(cursor: &mut Cursor<'_>, count: u16) -> Result<Vec<String>> {
    let mut names = Vec::new();

    for _ in 0..count {
        names.push(cursor.read_sized_string()?);
    }

    Ok(names)
}

/// Reads the per-block type indices with their file offsets.
fn read_type_indices(cursor: &mut Cursor<'_>, count: u32) -> Result<Vec<(BlockTypeIndex, usize)>> {
    let mut indices = Vec::new();

    for _ in 0..count {
        let offset = cursor.position();
        indices.push((BlockTypeIndex::new(cursor.read_u16()?), offset));
    }

    Ok(indices)
}

/// Reads the per-block body sizes.
fn read_sizes(cursor: &mut Cursor<'_>, count: u32) -> Result<Vec<u32>> {
    let mut sizes = Vec::new();

    for _ in 0..count {
        sizes.push(cursor.read_u32()?);
    }

    Ok(sizes)
}

/// Reads the fixed-string table.
fn read_fixed_strings(cursor: &mut Cursor<'_>, count: u32) -> Result<Vec<String>> {
    let mut strings = Vec::new();

    for _ in 0..count {
        strings.push(cursor.read_sized_string()?);
    }

    Ok(strings)
}

/// Skips the optional object-group size table.
fn skip_groups(cursor: &mut Cursor<'_>) -> Result<()> {
    let count = cursor.read_u32()?;

    for _ in 0..count {
        cursor.skip(GROUP_SIZE_BYTES)?;
    }

    Ok(())
}

/// Resolves type names and computes each body's span.
fn index_blocks(
    bytes: &[u8],
    type_names: &[String],
    type_indices: &[(BlockTypeIndex, usize)],
    sizes: &[u32],
    start: usize,
) -> Result<Vec<BlockRecord>> {
    let mut blocks = Vec::new();
    let mut offset = start;

    for (index, (type_index, type_offset)) in type_indices.iter().enumerate() {
        let name =
            type_names
                .get(type_index.index())
                .ok_or(NifError::BlockTypeIndexOutOfRange {
                    index: type_index.index() as u16,
                    count: type_names.len(),
                    offset: *type_offset,
                })?;
        let size = sizes[index];
        let end = offset
            .checked_add(size as usize)
            .ok_or(NifError::BlockOverrun {
                block: BlockId::from_raw(index as u32),
                offset,
                size,
            })?;

        if end > bytes.len() {
            return Err(NifError::BlockOverrun {
                block: BlockId::from_raw(index as u32),
                offset,
                size,
            });
        }

        blocks.push(BlockRecord {
            id: BlockId::from_raw(index as u32),
            type_index: *type_index,
            kind: BlockType::from_name(name),
            offset,
            size,
        });
        offset = end;
    }

    Ok(blocks)
}

/// Reads the footer root list.
fn read_roots(bytes: &[u8], last: Option<&BlockRecord>, fallback: usize) -> Result<Vec<BlockId>> {
    let offset = last.map_or(fallback, |record| record.offset + record.size as usize);

    if offset > bytes.len() {
        return Err(NifError::UnexpectedEof { offset });
    }

    let mut cursor = Cursor::new(&bytes[offset..], offset);
    let count = cursor.read_u32()?;
    let mut roots = Vec::new();

    for _ in 0..count {
        if let Some(root) = cursor.read_ref()? {
            roots.push(root);
        }
    }

    Ok(roots)
}
