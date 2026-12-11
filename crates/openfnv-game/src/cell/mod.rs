//! Loading the configured exterior cell and placing the player in it.

mod load;
mod located;
mod query;
mod spawn_point;
mod static_models;
mod target;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_formats::esm::LoadOrder;

pub use load::{CellLoaderPlugin, CellRingSettings, DEFAULT_RADIUS, MAX_RADIUS};
pub(crate) use load::{ModelSpawner, resolve_record};
pub use target::{CellCoord, CellSpace, CellTarget, DEFAULT_CELL, DEFAULT_WORLDSPACE};

/// The validated plugin load order built by the app at startup.
///
/// Formats owns [`LoadOrder`] without depending on Bevy. This resource keeps
/// the app-built order reachable from the cell loader.
#[derive(Debug, Clone, Resource)]
pub struct PluginLoadOrder {
    /// The validated order.
    pub order: Arc<LoadOrder>,
}

/// Returns whether the Bevy asset collections exist.
///
/// Headless tests use `MinimalPlugins` and have no render assets. The loaded
/// cell only needs those collections when a windowed render shell is present.
fn render_assets_available(
    meshes: Option<Res<Assets<Mesh>>>,
    materials: Option<Res<Assets<StandardMaterial>>>,
    images: Option<Res<Assets<Image>>>,
) -> bool {
    meshes.is_some() && materials.is_some() && images.is_some()
}
