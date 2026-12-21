//! Immediate and budgeted retirement for leaving scene chunks.

use bevy::prelude::*;

use crate::material::world::WorldMaterial;
use crate::scene::spawn::{SpawnedChunk, SpawningWindow};
use crate::terrain::material::TerrainMaterial;

/// Releases one excess hidden chunk immediately to keep the retire queue bounded.
pub(super) fn release_chunk_now(
    commands: &mut Commands,
    chunk: &SpawnedChunk,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    terrain_materials: &mut Assets<TerrainMaterial>,
    images: &mut Assets<Image>,
) {
    for entity in &chunk.entities {
        commands.entity(*entity).despawn();
    }

    commands.entity(chunk.root.entity()).despawn();

    for handle in &chunk.meshes {
        meshes.remove(handle.id());
    }

    for material in &chunk.materials {
        material.remove_from(materials, terrain_materials);
    }

    for handle in &chunk.images {
        images.remove(handle.id());
    }
}

/// Releases a cancelled spawning window without switching the visible scene.
pub(super) fn abandon_spawning(
    commands: &mut Commands,
    spawning: SpawningWindow,
    retiring: &mut Vec<SpawnedChunk>,
) {
    if let Some(active) = spawning.active {
        retire(commands, active.handles, retiring);
    }

    for chunk in spawning.spawned {
        retire(commands, chunk, retiring);
    }
}

/// Hides a chunk immediately and queues its assets for budgeted release.
pub(super) fn retire(
    commands: &mut Commands,
    chunk: SpawnedChunk,
    retiring: &mut Vec<SpawnedChunk>,
) {
    commands
        .entity(chunk.root.entity())
        .insert(Visibility::Hidden);
    retiring.push(chunk);
}
