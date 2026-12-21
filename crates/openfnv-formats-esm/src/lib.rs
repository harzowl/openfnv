#![deny(unsafe_code)]

//! Reader for the ESM/ESP plugin container used by Fallout: New Vegas.
//!
//! A plugin is a tree of records and groups. The reader indexes the tree once
//! and leaves typed record interpretation to later crates.

mod error;
mod plugin;
mod record;

#[cfg(test)]
mod tests;

pub use error::{EsmError, Result};
pub use openfnv_core::{FormId, ObjectId, PluginId, ResolvedFormId};
pub use plugin::discovery::installed_plugin_paths;
pub use plugin::library::PluginLibrary;
pub use plugin::load_order::LoadOrder;
pub use plugin::name::PluginName;
pub use plugin::set::PluginSet;
pub use plugin::{Plugin, PluginRecordSource, RecordInfo, RecordLocation};
pub use record::group::{Group, GroupKind, GroupLabel, GroupLocation};
pub use record::header::{HedrFields, Master, PluginHeader, RecordHeaderTail};
pub use record::offset::ByteIndex;
pub use record::signature::{RecordFlags, Signature};
pub use record::subrecord::Subrecord;
