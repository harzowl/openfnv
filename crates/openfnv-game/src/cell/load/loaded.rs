//! One loaded cell's entities, colliders, and owned landscape assets.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, TerrainMaterial};
use openfnv_formats::FormId;

/// One cell's spawned entities and colliders.
pub(super) struct LoadedCell {
    /// Root entity; despawning it removes the cell's terrain and models.
    pub(super) root: Entity,

    /// Static colliders owned by the cell.
    pub(super) colliders: Vec<ColliderHandle>,

    /// Landscape textures this cell contributed to the shared table.
    pub(super) textures: BTreeSet<FormId>,

    /// Landscape materials kept alive until the fade ends.
    pub(super) terrain_materials: Vec<Handle<TerrainMaterial>>,

    /// Weight images kept alive until the fade ends.
    pub(super) terrain_weights: Vec<Handle<Image>>,

    /// Whether the cell's encounter zone vetoes resets.
    pub(super) never_reset: bool,

    /// Editor ID for the overlay.
    pub(super) editor_id: Option<String>,
}
