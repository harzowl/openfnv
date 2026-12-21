//! Additional geometry channels stored in `NiAdditionalGeometryData`.
//!
//! Distant-land models carry one float per vertex in this block: the
//! `texcoord1` height the terrain LOD vertex shader geomorphs toward.

use crate::cursor::Cursor;
use crate::prelude::*;

/// Maximum channels followed in one block before treating the layout as
/// malformed.
const MAX_CHANNELS: usize = 64;

/// Maximum data blocks followed in one block before treating the layout as
/// malformed.
const MAX_DATA_BLOCKS: usize = 64;

/// One per-vertex channel from an `NiAdditionalGeometryData` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdditionalChannel {
    /// Raw channel type word from the block-info record.
    pub data_type: u32,

    /// Stored block-info width of one vertex's slice; floats() requires 4.
    pub bytes_per_vertex: u32,

    /// Channel bytes, one entry per vertex without interleaving.
    pub data: Vec<u8>,
}

impl AdditionalChannel {
    /// Reads this channel as one `f32` per vertex when it is four bytes wide.
    #[must_use]
    pub fn floats(&self) -> Option<Vec<f32>> {
        if self.bytes_per_vertex != 4 {
            return None;
        }

        Some(
            self.data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|bytes| f32::from_le_bytes(*bytes))
                .collect(),
        )
    }
}

/// Decoded extra per-vertex channels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdditionalGeometry {
    /// Vertex count declared by the block.
    pub vertices: usize,

    /// Channels in file order.
    pub channels: Vec<AdditionalChannel>,
}

/// One channel's block-info record.
struct ChannelInfo {
    /// Raw channel type word.
    data_type: u32,

    /// Floats() decodes a slice of this width only when it equals four.
    bytes_per_vertex: u32,

    /// Total channel bytes across all vertices.
    total_bytes: u32,

    /// Combined stride of all channels in the source data block.
    stride: u32,

    /// Source data block index.
    block: u32,

    /// Byte offset of this channel inside one vertex.
    offset: u32,
}

impl Nif {
    /// Parses an `NiAdditionalGeometryData` block, returning `None` for any
    /// other block type or when the block layout does not add up.
    pub fn parse_additional_geometry(&self, block: Block) -> Result<Option<AdditionalGeometry>> {
        if self.block_kind(block) != Some(BlockKind::AdditionalGeometryData) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        let Some(geometry) = read_additional_geometry(&mut cursor)? else {
            return Ok(None);
        };

        Ok(Some(geometry))
    }
}

/// Decodes the body of one `NiAdditionalGeometryData` block.
fn read_additional_geometry(cursor: &mut Cursor<'_>) -> Result<Option<AdditionalGeometry>> {
    let vertices = usize::from(cursor.u16()?);
    let infos = read_channel_infos(cursor)?;
    let Some(infos) = infos else {
        return Ok(None);
    };
    let data_blocks = read_data_blocks(cursor)?;
    let Some(data_blocks) = data_blocks else {
        return Ok(None);
    };

    Ok(build_channels(cursor, vertices, infos, &data_blocks)?
        .map(|channels| AdditionalGeometry { vertices, channels }))
}

/// Reads channel descriptions after the vertex count.
fn read_channel_infos(cursor: &mut Cursor<'_>) -> Result<Option<Vec<ChannelInfo>>> {
    let count = cursor.u32()? as usize;

    if count > MAX_CHANNELS {
        return Ok(None);
    }

    let mut infos = Vec::with_capacity(count);

    for _ in 0..count {
        let data_type = cursor.u32()?;
        let bytes_per_vertex = cursor.u32()?;
        let total_bytes = cursor.u32()?;
        let stride = cursor.u32()?;
        let block = cursor.u32()?;
        let offset = cursor.u32()?;
        let _unknown = cursor.u8()?;

        infos.push(ChannelInfo {
            data_type,
            bytes_per_vertex,
            total_bytes,
            stride,
            block,
            offset,
        });
    }

    Ok(Some(infos))
}

/// Reads the data-block table that follows the channel descriptions.
fn read_data_blocks(cursor: &mut Cursor<'_>) -> Result<Option<Vec<Option<Vec<u8>>>>> {
    let block_count = cursor.u32()? as usize;

    if block_count > MAX_DATA_BLOCKS {
        return Ok(None);
    }

    let mut blocks = Vec::with_capacity(block_count);

    for _ in 0..block_count {
        let has_data = cursor.u8()? != 0;

        if !has_data {
            blocks.push(None);

            continue;
        }

        let block_size = cursor.u32()? as usize;
        let sub_block_count = cursor.u32()? as usize;
        cursor.take_repeated(sub_block_count, 4)?;

        let data_count = cursor.u32()? as usize;
        cursor.take_repeated(data_count, 4)?;

        let total = block_size
            .checked_mul(data_count)
            .ok_or(NifError::UnexpectedEof {
                offset: cursor.offset(),
            })?;

        blocks.push(Some(cursor.take(total)?.to_vec()));
    }

    Ok(Some(blocks))
}

/// De-interleaves each channel description into per-vertex bytes.
fn build_channels(
    cursor: &Cursor<'_>,
    vertices: usize,
    infos: Vec<ChannelInfo>,
    data_blocks: &[Option<Vec<u8>>],
) -> Result<Option<Vec<AdditionalChannel>>> {
    let mut channels = Vec::with_capacity(infos.len());

    for info in infos {
        let Some(block) = data_blocks
            .get(info.block as usize)
            .and_then(Option::as_deref)
        else {
            return Ok(None);
        };
        let per_vertex = info.bytes_per_vertex as usize;
        let stride = info.stride as usize;
        let offset = info.offset as usize;
        let total_bytes = info.total_bytes as usize;
        let mut data = Vec::with_capacity(total_bytes);

        for vertex in 0..vertices {
            let start = vertex
                .checked_mul(stride)
                .and_then(|base| base.checked_add(offset))
                .ok_or(NifError::UnexpectedEof {
                    offset: cursor.offset(),
                })?;
            let end = start
                .checked_add(per_vertex)
                .ok_or(NifError::UnexpectedEof {
                    offset: cursor.offset(),
                })?;
            let Some(bytes) = block.get(start..end) else {
                return Ok(None);
            };

            data.extend_from_slice(bytes);
        }

        channels.push(AdditionalChannel {
            data_type: info.data_type,
            bytes_per_vertex: info.bytes_per_vertex,
            data,
        });
    }

    Ok(Some(channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds one `NiAdditionalGeometryData` block body with one float channel.
    fn block(heights: &[f32]) -> Vec<u8> {
        let count = heights.len() as u32;
        let mut body = (count as u16).to_le_bytes().to_vec();
        body.extend(1u32.to_le_bytes());

        for value in [1u32, 4, 4 * count, 4, 0, 0] {
            body.extend(value.to_le_bytes());
        }

        body.push(2);
        body.extend(1u32.to_le_bytes());
        body.push(1);

        for value in [4 * count, 1, 0, 1, 4] {
            body.extend(value.to_le_bytes());
        }

        for height in heights {
            body.extend(height.to_le_bytes());
        }

        body
    }

    #[test]
    fn decodes_lod_morph_heights() {
        let bytes = block(&[4280.0, 4240.0, 4320.0]);
        let mut cursor = Cursor::start(&bytes);
        let geometry = read_additional_geometry(&mut cursor)
            .expect("parse")
            .expect("geometry");

        assert_eq!(geometry.vertices, 3);
        assert_eq!(geometry.channels.len(), 1);
        assert_eq!(
            geometry.channels[0].floats().expect("floats"),
            vec![4280.0, 4240.0, 4320.0]
        );
    }

    #[test]
    fn rejects_truncated_blocks() {
        let mut bytes = block(&[1.0, 2.0]);
        bytes.truncate(bytes.len() - 2);

        let mut cursor = Cursor::start(&bytes);

        assert!(read_additional_geometry(&mut cursor).is_err());
    }
}
