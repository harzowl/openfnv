#![deny(unsafe_code)]

//! Reader for the ESM/ESP plugin container used by Fallout: New Vegas.
//!
//! A plugin is a tree of records and groups. The reader indexes the tree once
//! and leaves typed record interpretation to later crates.

mod bytes;
mod compression;
mod error;
mod group;
mod header;
mod load_order;
mod plugin;
mod plugin_set;
mod signature;
mod subrecord;

#[cfg(test)]
mod synthetic;

#[cfg(test)]
mod tests;

pub use error::{EsmError, Result};
pub use group::{Group, GroupKind, GroupLabel};
pub use header::{Master, PluginHeader};
pub use load_order::LoadOrder;
pub use openfnv_core::{FormId, ObjectId, PluginId, ResolvedFormId};
pub use plugin::{Plugin, RecordInfo};
pub use plugin_set::PluginSet;
pub use signature::{RecordFlags, Signature};
pub use subrecord::Subrecord;
