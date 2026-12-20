#![deny(unsafe_code)]

//! Readers for FaceGen morph sidecar files such as `.tri` speech shapes.

mod cursor;
mod egm;
mod egt;
mod error;
mod tri;

#[cfg(test)]
mod tests;

pub use egm::{EgmFile, EgmMode};
pub use egt::{EgtFile, EgtMode, EgtTexture};
pub use error::{FaceGenError, Result};
pub use tri::TriFile;
