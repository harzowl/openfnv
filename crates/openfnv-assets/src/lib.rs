#![deny(unsafe_code)]

//! Game data directory and archive access.
//!
//! The source opens the retail archives once and reads models and textures on
//! demand. It does not own GPU resources or decoded forms.

mod cache;
mod error;
mod source;

#[cfg(test)]
mod tests;

pub use cache::AssetCacheMetrics;
pub use error::{ArchiveFailure, ArchiveName, AssetError, Result};
pub use source::AssetSource;
