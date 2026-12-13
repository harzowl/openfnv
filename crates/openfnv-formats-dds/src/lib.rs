#![deny(unsafe_code)]

//! Reader for DirectDraw Surface textures.
//!
//! The reader parses the fixed 128-byte header, recognises the block and
//! uncompressed formats Fallout: New Vegas ships, and computes the offset and
//! size of every mip level. It does not decode pixels.

mod dds;
mod error;
mod format;

#[cfg(test)]
mod tests;

pub use dds::{Dds, MipLevel};
pub use error::{DdsError, Result};
pub use format::PixelFormat;
