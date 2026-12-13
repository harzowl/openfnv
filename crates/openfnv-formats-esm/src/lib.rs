#![deny(unsafe_code)]

//! Reader for the ESM/ESP plugin container used by Fallout: New Vegas.
//!
//! A plugin is a tree of records and groups. The reader indexes the tree once
//! and leaves typed record interpretation to later crates.

mod bytes;
mod compression;
mod error;
mod form_id;
mod group;
mod header;
mod plugin;
mod plugin_set;
mod signature;
mod subrecord;

#[cfg(test)]
mod synthetic;

#[cfg(test)]
mod tests;

pub use error::{EsmError, Result};
pub use form_id::{FormId, LoadOrder, ResolvedFormId};
pub use group::{Group, GroupKind, GroupLabel};
pub use header::{Master, PluginHeader};
pub use plugin::{Plugin, RecordInfo};
pub use plugin_set::PluginSet;
pub use signature::{RecordFlags, Signature};
pub use subrecord::Subrecord;
