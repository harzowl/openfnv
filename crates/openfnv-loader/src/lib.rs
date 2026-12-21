#![deny(unsafe_code)]

//! Builds runtime worlds from plugin records.
//!
//! The loader walks a plugin in load order, resolves FormIDs, decodes the
//! typed first-cell records and feeds the runtime world. Format, data and
//! world crates stay independent of each other where possible.

mod error;
mod loader;

#[cfg(test)]
mod tests;

pub use error::{LoadError, Result};
pub use loader::{DeferredCellWorker, DeferredCells, DeferredLoad, LoadStats, Loader};
