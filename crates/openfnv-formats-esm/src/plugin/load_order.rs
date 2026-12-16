//! Plugin load order and master resolution.

use std::collections::HashMap;

use openfnv_core::{FormId, ObjectId, PluginId, ResolvedFormId};

use crate::error::{EsmError, Result};
use crate::record::header::Master;

/// The largest load order the high byte of a FormID can address.
const MAX_PLUGINS: usize = 255;

/// The highest object ID reserved for built-in forms in the base plugin.
const RESERVED_OBJECT_ID_MAX: u32 = 0x7ff;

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

    /// Returns the caller's order unchanged; master and FormID indices refer to
    /// this slice.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Case-insensitive lookup; returns `None` when the plugin is absent.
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

        if object_id != ObjectId::ZERO && object_id.raw() <= RESERVED_OBJECT_ID_MAX {
            return Ok(ResolvedFormId::from_parts(PluginId::from_raw(0), object_id));
        }

        let owner = usize::from(form_id.plugin_id().raw());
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
            PluginId::from_raw(plugin_index),
            form_id.object_id(),
        ))
    }
}

/// Lower-cases a plugin name for comparison.
fn normalize(name: &str) -> String {
    name.to_ascii_lowercase()
}
