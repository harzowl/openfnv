//! Scene chunk stream systems for spawning and retiring assets.

use bevy::prelude::*;

use super::{ChunkStreamResource, SpawnAssets, SpawnOptions};
use crate::material::world::WorldMaterial;
use crate::scene::spawn::SceneSpawnTuning;
use crate::settings::RenderSettings;
use crate::sky::SkyLookFrame;
use crate::terrain::material::{TerrainMaterial, TerrainUniform};

/// Mesh, material and image asset stores touched while spawning chunks.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct SceneAssets<'w> {
    /// Scene mesh assets.
    pub(crate) mesh_assets: ResMut<'w, Assets<Mesh>>,

    /// World material assets.
    pub(crate) material_assets: ResMut<'w, Assets<WorldMaterial>>,

    /// Blended landscape materials owned by spawned terrain meshes.
    pub(crate) terrain_material_assets: ResMut<'w, Assets<TerrainMaterial>>,

    /// Decoded texture images.
    pub(crate) image_assets: ResMut<'w, Assets<Image>>,
}

/// Applies a few prepared meshes and textures for entering chunks.
pub(crate) fn spawn_chunk_stream<R: ChunkStreamResource>(
    mut commands: Commands,
    settings: Res<RenderSettings>,
    sky_frame: Res<SkyLookFrame>,
    mut assets: SceneAssets,
    mut stream: ResMut<R>,
) {
    stream.chunks_mut().spawn(
        &mut commands,
        SpawnOptions {
            tuning: SceneSpawnTuning {
                transparency_coverage: settings.transparency_coverage(),
                object_fade_multiplier: settings.lod().fades.object_fade_multiplier,
            },
            terrain_uniform: TerrainUniform::from_look(sky_frame.look_or_neutral()),
        },
        SpawnAssets {
            meshes: &mut assets.mesh_assets,
            materials: &mut assets.material_assets,
            terrain_materials: &mut assets.terrain_material_assets,
            images: &mut assets.image_assets,
        },
    );
}

/// Releases hidden chunks a few assets at a time.
pub(crate) fn retire_chunk_stream<R: ChunkStreamResource>(
    mut commands: Commands,
    mut stream: ResMut<R>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut terrain_materials: ResMut<Assets<TerrainMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    stream.chunks_mut().retire(
        &mut commands,
        &mut materials,
        &mut terrain_materials,
        &mut images,
        &mut meshes,
    );
}

/// Advances full-detail chunk handover fades and finishes faded-out chunks.
pub(crate) fn update_chunk_stream_fades<R: ChunkStreamResource>(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut stream: ResMut<R>,
) {
    stream
        .chunks_mut()
        .update_fades(&mut commands, time.delta_secs(), &mut materials);
}

impl crate::scene::spawn::SpawnedMaterial {
    /// Removes this spawned material from its owning asset collection.
    pub(super) fn remove_from(
        &self,
        materials: &mut Assets<WorldMaterial>,
        terrain_materials: &mut Assets<TerrainMaterial>,
    ) {
        match self {
            Self::World { handle } => {
                materials.remove(handle.id());
            }
            Self::Terrain { handle } => {
                terrain_materials.remove(handle.id());
            }
        }
    }
}
