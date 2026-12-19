#![deny(unsafe_code)]

//! Reader and sampler for Gamebryo KF animation files.

mod cursor;
mod error;
mod interpolator;
mod keys;
mod parse;
mod sample;
mod sequence;

#[cfg(test)]
mod tests;

pub use error::{KfError, Result};
pub use interpolator::KfTransform;
pub use sample::KfPose;
pub use sequence::{ControllerTrack, KfSequence, TextKey, parse};

/// Largest KF file accepted before parsing refuses the input.
pub(crate) const MAX_KF_BYTES: usize = 128 * 1024 * 1024;
