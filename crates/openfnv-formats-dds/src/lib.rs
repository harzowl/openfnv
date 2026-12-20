#![deny(unsafe_code)]

//! Reader for DirectDraw Surface textures.
//!
//! The reader parses the fixed 128-byte header, recognises the block and
//! uncompressed formats Fallout: New Vegas ships, and computes the offset and
//! size of every mip level. Base mip levels can decode to RGBA8 for CPU composition.

mod dds;
mod error;

#[cfg(test)]
mod tests;

pub use dds::decode::RgbaImage;
pub use dds::format::PixelFormat;
pub use dds::{Dds, MipLevel};
pub use error::{DdsError, Result};
