//! DDS texture parsing and CPU decoding.
//!
//! The reader accepts the D3D9-era DDS subset used by the base game: BC1,
//! BC2, BC3, and uncompressed 24- or 32-bit RGB(A). DXT2, DXT4, DX10 headers,
//! volume textures, and cube maps are rejected with typed errors.
//!
//! The decoded bytes are RGBA8 with no colour-space conversion. The material
//! or renderer chooses sRGB or linear sampling for the slot.

mod bc;
mod decode;
mod error;
mod format;
mod four_cc;
mod header;
mod image;

pub use error::DdsError;
pub use format::DdsFormat;
pub use four_cc::FourCc;
pub use image::{DdsImage, DdsLevel, DecodedLevel};
