//! Synthetic DDS builders used by the parser and decoder tests.

mod blocks;
mod builder;

pub use blocks::{
    all_cube_faces, bc1_block, bc1_mip_texture, bc1_texture, bc2_texture, bc3_texture, solid_bc1,
    uncompressed_texture,
};
pub use builder::{BGR_MASKS, BGRA_MASKS, DdsBuilder, Masks, RGB_MASKS, RGBA_MASKS};
