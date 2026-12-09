//! Block and texture helpers for DDS tests.

use super::builder::{DdsBuilder, Masks};

/// All six cube-face bits.
const CUBE_FACE_ALL: u32 = 0xFC00;

/// Bits per BC3 alpha selector.
const ALPHA_INDEX_BITS: u32 = 3;

/// Mask for one BC3 alpha selector.
const ALPHA_INDEX_MASK: u8 = 0x7;

/// Builds one BC1 colour block.
pub fn bc1_block(color0: u16, color1: u16, indices: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8);
    bytes.extend_from_slice(&color0.to_le_bytes());
    bytes.extend_from_slice(&color1.to_le_bytes());
    bytes.extend_from_slice(&indices.to_le_bytes());
    bytes
}

/// Builds one BC2 block with explicit nibble alpha.
pub fn bc2_block(alpha: [u8; 8], color0: u16, color1: u16, indices: u32) -> Vec<u8> {
    let mut bytes = alpha.to_vec();
    bytes.extend_from_slice(&bc1_block(color0, color1, indices));
    bytes
}

/// Builds one BC3 block with interpolated alpha.
pub fn bc3_block(
    alpha_endpoints: [u8; 2],
    alpha_indices: [u8; 6],
    color0: u16,
    color1: u16,
    indices: u32,
) -> Vec<u8> {
    let mut bytes = alpha_endpoints.to_vec();
    bytes.extend_from_slice(&alpha_indices);
    bytes.extend_from_slice(&bc1_block(color0, color1, indices));
    bytes
}

/// Packs sixteen 3-bit selectors into the six-byte BC3 alpha stream.
pub fn pack_alpha_indices(selectors: [u8; 16]) -> [u8; 6] {
    let mut packed = 0u64;

    for (pixel, selector) in selectors.iter().enumerate() {
        packed |= u64::from(*selector & ALPHA_INDEX_MASK) << (ALPHA_INDEX_BITS * pixel as u32);
    }

    let bytes = packed.to_le_bytes();
    let mut result = [0u8; 6];
    result.copy_from_slice(&bytes[..6]);
    result
}

/// Builds a solid BC1 block.
pub fn solid_bc1(color: u16) -> Vec<u8> {
    bc1_block(color, color, 0)
}

/// Builds a 4x4 BC1 texture with one block.
pub fn bc1_texture(color0: u16, color1: u16, indices: u32) -> Vec<u8> {
    DdsBuilder::new()
        .size(4, 4)
        .bc1()
        .payload(&bc1_block(color0, color1, indices))
        .build()
}

/// Builds a 4x4 BC2 texture with one block.
pub fn bc2_texture(alpha: [u8; 8], color0: u16, color1: u16, indices: u32) -> Vec<u8> {
    DdsBuilder::new()
        .size(4, 4)
        .bc2()
        .payload(&bc2_block(alpha, color0, color1, indices))
        .build()
}

/// Builds a 4x4 BC3 texture with one block.
pub fn bc3_texture(
    alpha_endpoints: [u8; 2],
    selectors: [u8; 16],
    color0: u16,
    color1: u16,
    indices: u32,
) -> Vec<u8> {
    let alpha_indices = pack_alpha_indices(selectors);

    DdsBuilder::new()
        .size(4, 4)
        .bc3()
        .payload(&bc3_block(
            alpha_endpoints,
            alpha_indices,
            color0,
            color1,
            indices,
        ))
        .build()
}

/// Builds an uncompressed texture with the given layout and payload.
pub fn uncompressed_texture(
    width: u32,
    height: u32,
    bits: u32,
    masks: Masks,
    payload: &[u8],
) -> Vec<u8> {
    DdsBuilder::new()
        .size(width, height)
        .rgb(bits, masks)
        .payload(payload)
        .build()
}

/// Builds a 4x4 BC1 texture with a three-level mip chain.
pub fn bc1_mip_texture() -> Vec<u8> {
    let payload = [solid_bc1(0xF800), solid_bc1(0x07E0), solid_bc1(0x001F)].concat();

    DdsBuilder::new()
        .size(4, 4)
        .mips(3)
        .bc1()
        .payload(&payload)
        .build()
}

/// Builds a cube map with all six face bits.
pub fn all_cube_faces() -> u32 {
    CUBE_FACE_ALL
}
