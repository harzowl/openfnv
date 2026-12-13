#![deny(unsafe_code)]

//! Typed records decoded from ESM/ESP subrecords.
//!
//! The container layer exposes raw signatures and payloads. This crate turns
//! the subset needed by the world layer into concrete forms. It does not own
//! runtime state; arenas and references belong to `openfnv-world`.

mod bytes;
mod error;
mod records;
mod signature;

#[cfg(test)]
mod tests;

pub use error::{DataError, Result};
pub use records::{Cell, CellGrid, Named, Reference, Static, Vector3, Worldspace};
pub use signature::RecordKind;
