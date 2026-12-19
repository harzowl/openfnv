#![deny(unsafe_code)]

//! Readers for FaceGen morph sidecar files such as `.tri` speech shapes.

mod error;
mod tri;

#[cfg(test)]
mod tests;

pub use error::{FaceGenError, Result};
pub use tri::TriFile;
