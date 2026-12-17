#![deny(unsafe_code)]

//! Game data directory and archive access.
//!
//! The source opens the retail archives once and reads models and textures on
//! demand. It does not own GPU resources or decoded forms.

mod error;
mod source;

#[cfg(test)]
mod tests;

pub use error::{AssetError, Result};
pub use source::{AssetCacheMetrics, AssetSource};
