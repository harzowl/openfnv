//! Bevy asset resources used by the cell loader.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::TerrainMaterial;

/// Mesh, material, terrain and image assets written by the loader.
#[derive(SystemParam)]
pub(crate) struct AssetWorld<'w> {
    /// Mesh assets.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Material assets.
    pub(crate) materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Landscape material assets.
    pub(crate) terrain_materials: ResMut<'w, Assets<TerrainMaterial>>,

    /// Image assets.
    pub(crate) images: ResMut<'w, Assets<Image>>,
}

/// Cell output and asset resources used by the streaming systems.
#[derive(SystemParam)]
pub(crate) struct LoadWorld<'w> {
    /// Cell output resources.
    pub(super) output: super::CellOutput<'w>,

    /// Asset resources.
    pub(super) assets: AssetWorld<'w>,
}
