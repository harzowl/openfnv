//! Header-only plugin discovery with lazy body opening in load order.

use std::path::{Path, PathBuf};

use crate::error::{EsmError, Result};
use crate::plugin::Plugin;
use crate::plugin::load_order::LoadOrder;
use crate::record::header::PluginHeader;

/// One plugin path and the header read during discovery.
struct PluginEntry {
    /// Filename used by load-order lookups.
    name: String,

    /// Path opened when the loader needs this plugin body.
    path: PathBuf,

    /// Header already read by discovery and validation.
    header: PluginHeader,
}

/// Plugin metadata validated as a set, opening bodies only when requested.
///
/// Discovery reads each `TES4` header to verify masters and the load order,
/// but does not retain every plugin file in memory. The loader opens one body
/// at a time in load order and drops it after walking its records.
pub struct PluginLibrary {
    /// Plugin paths and headers in caller-supplied load order.
    entries: Vec<PluginEntry>,

    /// Name-to-position map built from the plugin filenames.
    load_order: LoadOrder,
}

impl PluginLibrary {
    /// Reads headers and validates the load order without opening record bodies.
    ///
    /// Every declared master must be present in the library, matching
    /// [`PluginSet::open`](crate::PluginSet::open).
    pub fn open<I, P>(paths: I) -> Result<Self>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let mut entries = Vec::new();
        let mut names = Vec::new();

        for path in paths {
            let path = path.as_ref().to_path_buf();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("plugin")
                .to_string();
            let header = Plugin::open_header(&path)?;
            names.push(name.clone());
            entries.push(PluginEntry { name, path, header });
        }

        let load_order = LoadOrder::new(names)?;

        for entry in &entries {
            for master in entry.header.master_names() {
                if load_order.index_of(master).is_none() {
                    return Err(EsmError::MissingMaster {
                        name: master.to_string(),
                    });
                }
            }
        }

        Ok(Self {
            entries,
            load_order,
        })
    }

    /// Returns plugin filenames in the caller-supplied order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.name.as_str())
    }

    /// Returns the number of plugins in the library.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the library contains no plugins.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the validated load-order mapping.
    #[must_use]
    pub const fn load_order(&self) -> &LoadOrder {
        &self.load_order
    }

    /// Opens one plugin body by load-order index, dropping nothing else.
    pub fn open_index(&self, index: usize) -> Result<Plugin> {
        let entry = self
            .entries
            .get(index)
            .ok_or_else(|| EsmError::PluginNotInLoadOrder {
                name: index.to_string(),
            })?;

        Plugin::open(&entry.path)
    }
}
