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
use openfnv_formats::FormId;
use openfnv_formats::esm::LoadOrder;

pub use load::{
    CellLoaderPlugin, CellRingSettings, DEFAULT_RADIUS, InitialLoad, MAX_RADIUS, TerrainLodCache,
    TerrainLodReady, WorldReady,
};
pub use load::{ItemInfo, item_info};
pub(crate) use load::{ModelSpawner, resolve_record};
pub use target::{CellCoord, CellSpace, CellTarget, DEFAULT_CELL, DEFAULT_WORLDSPACE};

/// The cell currently loaded as the player's target.
#[derive(Debug, Clone, Default, Resource)]
pub struct CurrentCell {
    /// Exterior grid coordinate or interior space.
    pub space: Option<CellSpace>,

    /// The cell's file-local FormID.
    pub form_id: Option<FormId>,

    /// The cell's editor ID, when it has one.
    pub editor_id: Option<String>,
}

impl CurrentCell {
    /// Captures one located cell.
    pub(crate) fn from_cell(cell: &query::LocatedCell) -> Self {
        Self {
            space: Some(cell.space),
            form_id: Some(cell.form_id),
            editor_id: cell.editor_id.clone(),
        }
    }
}

/// Requests a cell reload from a save.
#[derive(Debug, Clone, Message)]
pub struct CellReloadRequest {
    /// The saved worldspace and cell target.
    pub target: CellTarget,

    /// Saved capsule centre in game units.
    pub position: Vec3,

    /// Saved yaw in radians.
    pub yaw: f32,

    /// Saved pitch in radians.
    pub pitch: f32,

    /// Whether the saved cell is an interior.
    pub interior: bool,
}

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
