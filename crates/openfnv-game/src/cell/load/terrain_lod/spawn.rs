//! Spawning one generated terrain block.

use std::sync::Arc;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use openfnv_engine::{mesh_from_indices_with_skirts_and_uv1, to_bevy};
use openfnv_formats::nif::{Color, NifMesh, Vector2, Vector3 as NifVector3};
use openfnv_formats::terrain::CELL_SIZE;

use super::super::lod::{
    LodChunk, LodFade, LodFadeState, LodKind, LodRequest, LodTerrain, filtered_terrain,
};
use super::{CachedTerrain, SpawnResources, TerrainBlock};

/// Spawns the generated terrain block requested by one LOD chunk.
pub(crate) fn spawn_generated(
    commands: &mut Commands,
    resources: SpawnResources<'_, '_>,
    request: LodRequest,
) -> bool {
    let SpawnResources {
        source,
        output,
        assets,
        cache,
        prefetch,
    } = resources;
    let Some(block) = request.generated.clone() else {
        return false;
    };
    let Some(cached) = prefetch.take(&block) else {
        return false;
    };
    let mesh = block_mesh(&cached, &block, request.filter.drawn());
    let material = cache.terrain_material(
        &request.path,
        &cached,
        source,
        &mut output.conversion,
        assets,
    );
    let origin = NifVector3::new(
        block.base.0 as f32 * CELL_SIZE,
        block.base.1 as f32 * CELL_SIZE,
        0.0,
    );
    let transform = Transform {
        translation: to_bevy(origin) + request.extra,
        ..default()
    };

    commands.spawn((
        Mesh3d(assets.meshes.add(mesh)),
        MeshMaterial3d(material),
        NotShadowCaster,
        transform,
        LodTerrain,
        LodFade {
            state: LodFadeState::Active,
            participating: false,
            original_mode: AlphaMode::Opaque,
            original_alpha: 1.0,
        },
        LodChunk {
            path: request.path,
            base: block.base,
            level: block.level,
            kind: LodKind::Terrain,
            loaded: Arc::clone(request.filter.drawn()),
        },
    ));

    true
}

/// Builds one block mesh from its cached geometry.
fn block_mesh(
    cached: &CachedTerrain,
    block: &TerrainBlock,
    drawn: &Arc<crate::cell::load::lod::DrawnCells>,
) -> Mesh {
    let nif = cached_mesh(cached);
    let indices = filtered_terrain(&nif, block.base, drawn);
    let uv1 = block_uv1(cached, block.level);

    mesh_from_indices_with_skirts_and_uv1(&nif, indices, &uv1, 16.0)
}

/// Builds the block-wide weight UVs for one cached block.
fn block_uv1(cached: &CachedTerrain, level: i32) -> Vec<[f32; 2]> {
    let block_size = level as f32 * CELL_SIZE;

    cached
        .positions
        .iter()
        .map(|position| [position[0] / block_size, position[1] / block_size])
        .collect()
}

/// Builds NIF-space geometry from one cached block.
fn cached_mesh(cached: &CachedTerrain) -> NifMesh {
    let positions = cached
        .positions
        .iter()
        .map(|position| NifVector3::new(position[0], position[1], position[2]))
        .collect();
    let normals = cached
        .normals
        .iter()
        .map(|normal| NifVector3::new(normal[0], normal[1], normal[2]))
        .collect();
    let uvs = cached
        .uvs
        .iter()
        .map(|uv| Vector2 { x: uv[0], y: uv[1] })
        .collect();
    let colors = cached
        .colors
        .iter()
        .map(|color| Color {
            red: color[0],
            green: color[1],
            blue: color[2],
            alpha: color[3],
        })
        .collect();

    NifMesh {
        positions,
        normals,
        uvs,
        colors,
        indices: cached.indices.clone(),
        ..default()
    }
}
