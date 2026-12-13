//! File-local FormIDs, resolved FormIDs and load-order mapping.

use std::collections::HashMap;

use crate::error::{EsmError, Result};
use crate::header::Master;

/// The largest load order the high byte of a FormID can address.
const MAX_PLUGINS: usize = 255;

/// The highest object ID reserved for built-in forms in the base plugin.
const RESERVED_OBJECT_ID_MAX: u32 = 0x7ff;

/// A file-local FormID.
///
/// The high byte indexes the plugin's own master list or its own record space.
/// It is not a load-order index until [`LoadOrder::resolve`] maps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormId {
    /// The stored 32-bit value.
    raw: u32,
}

impl FormId {
    /// Wraps a raw value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Builds a value from a plugin index and an object ID.
    #[must_use]
    pub const fn from_parts(plugin_index: u8, object_id: u32) -> Self {
        Self {
            raw: (plugin_index as u32) << 24 | (object_id & 0x00FF_FFFF),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the file-local plugin index in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        (self.raw >> 24) as u8
    }

    /// Returns the object ID in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.raw & 0x00FF_FFFF
    }
}

/// A FormID whose high byte is a load-order index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedFormId {
    /// The resolved value, stored with the same layout as a file-local ID.
    id: FormId,
}

impl ResolvedFormId {
    /// Builds a value from a load-order index and an object ID.
    #[must_use]
    pub const fn from_parts(plugin_index: u8, object_id: u32) -> Self {
        Self {
            id: FormId::from_parts(plugin_index, object_id),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.id.raw()
    }

    /// Returns the load-order index in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        self.id.plugin_index()
    }

    /// Returns the object ID in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.id.object_id()
    }
}

/// An ordered set of plugin names with master resolution.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadOrder {
    /// Plugin names in load order.
    names: Vec<String>,

    /// Lower-case name to load-order position.
    positions: HashMap<String, usize>,
}

impl LoadOrder {
    /// Builds a load order from plugin names.
    ///
    /// Names are compared case-insensitively. The same name may not appear twice.
    pub fn new(names: Vec<String>) -> Result<Self> {
        if names.len() > MAX_PLUGINS {
            return Err(EsmError::TooManyPlugins {
                count: names.len(),
                limit: MAX_PLUGINS,
            });
        }

        let mut positions = HashMap::new();

        for (index, name) in names.iter().enumerate() {
            let key = normalize(name);

            if positions.insert(key, index).is_some() {
                return Err(EsmError::DuplicatePlugin { name: name.clone() });
            }
        }

        Ok(Self { names, positions })
    }

    /// Returns the plugin names in load order.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Returns the load-order position of a plugin name.
    #[must_use]
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.positions.get(&normalize(name)).copied()
    }

    /// Maps a file-local FormID into the load order.
    ///
    /// The high byte of the FormID selects a master by its position in the
    /// plugin's `MAST` list, or the plugin itself when it equals the master
    /// count. Object IDs from 1 through `0x7ff` are reserved: the engine
    /// clears their high byte, so they always belong to the base plugin. A
    /// missing master is a hard error.
    pub fn resolve(
        &self,
        plugin: &str,
        masters: &[Master],
        form_id: FormId,
    ) -> Result<ResolvedFormId> {
        let current = self
            .index_of(plugin)
            .ok_or_else(|| EsmError::PluginNotInLoadOrder {
                name: plugin.to_string(),
            })?;
        let object_id = form_id.object_id();

        if object_id != 0 && object_id <= RESERVED_OBJECT_ID_MAX {
            return Ok(ResolvedFormId::from_parts(0, object_id));
        }

        let owner = usize::from(form_id.plugin_index());
        let owner_position = if owner < masters.len() {
            let master = &masters[owner];
            self.index_of(master.name())
                .ok_or_else(|| EsmError::MissingMaster {
                    name: master.name().to_string(),
                })?
        } else if owner == masters.len() {
            current
        } else {
            return Err(EsmError::UnresolvableFormId {
                form_id,
                plugin: plugin.to_string(),
            });
        };

        let plugin_index =
            u8::try_from(owner_position).map_err(|_| EsmError::UnresolvableFormId {
                form_id,
                plugin: plugin.to_string(),
            })?;

        Ok(ResolvedFormId::from_parts(
            plugin_index,
            form_id.object_id(),
        ))
    }
}

/// Lower-cases a plugin name for comparison.
fn normalize(name: &str) -> String {
    name.to_ascii_lowercase()
}
