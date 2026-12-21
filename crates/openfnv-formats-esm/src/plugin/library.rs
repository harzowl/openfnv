//! Header-only plugin discovery with lazy body opening in load order.

use std::path::{Path, PathBuf};

use openfnv_core::{FormId, ResolvedFormId};

use crate::error::{EsmError, Result};
use crate::plugin::load_order::LoadOrder;
use crate::plugin::{Plugin, PluginRecordSource};
use crate::record::header::PluginHeader;

/// Filename and path of one discovered plugin.
struct PluginLocation {
    /// Filename used by load-order lookups.
    name: String,

    /// Path opened when the loader needs this plugin body.
    path: PathBuf,
}

impl PluginLocation {
    /// Returns the plugin filename.
    fn name(&self) -> &str {
        &self.name
    }

    /// Returns the plugin path.
    fn path(&self) -> &Path {
        &self.path
    }
}

/// One plugin path and the header read during discovery.
struct PluginEntry {
    /// Filename and path used by load-order lookups and body opening.
    location: PluginLocation,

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
            let header = PluginHeader::open(&path)?;
            names.push(name.clone());
            entries.push(PluginEntry {
                location: PluginLocation { name, path },
                header,
            });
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
        self.entries.iter().map(|entry| entry.location.name())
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
        let entry = self.entry(index)?;

        Plugin::open(entry.location.path())
    }

    /// Opens a seek-based reader for one plugin's deferred records.
    pub fn open_record_source(&self, index: usize) -> Result<PluginRecordSource> {
        let entry = self.entry(index)?;

        Plugin::record_source(entry.location.path())
    }

    /// Resolves a file-local FormID from one plugin through this load order.
    pub fn resolve(&self, index: usize, form_id: FormId) -> Result<ResolvedFormId> {
        let entry = self.entry(index)?;

        self.load_order
            .resolve(entry.location.name(), &entry.header.masters, form_id)
    }

    /// Returns one validated entry or a load-order error for a bad index.
    fn entry(&self, index: usize) -> Result<&PluginEntry> {
        self.entries
            .get(index)
            .ok_or_else(|| EsmError::PluginNotInLoadOrder {
                name: index.to_string(),
            })
    }
}
