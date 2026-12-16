#![deny(unsafe_code)]

//! Reader for Bethesda's BSA archive format as used by Fallout: New Vegas.
//!
//! The archive is indexed once and file bytes are read on demand. The public
//! entry point is [`Archive`]; path canonicalisation lives in [`ArchivePath`].

mod archive;
mod error;

#[cfg(test)]
mod tests;

pub use archive::path::{ArchivePath, PathError};
pub use archive::{Archive, Entry};
pub use error::BsaError;
