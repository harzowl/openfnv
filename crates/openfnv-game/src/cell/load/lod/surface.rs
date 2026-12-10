//! Filtering and spawning one LOD mesh.

use bevy::prelude::*;
use openfnv_engine::{
    ConvertedEntity, mesh_from_indices, mesh_from_indices_with_skirts, to_bevy, to_bevy_transform,
};
use openfnv_formats::asset::AssetSource;
use openfnv_formats::nif::{NifMesh, NifSegment, Vector3 as NifVector3};
use openfnv_formats::terrain::CELL_SIZE;

use super::super::super::static_models::PlacedModel;
use super::super::{AssetWorld, CellOutput};
use super::Filter;
use std::sync::Arc;

use super::types::{
    ChunkMask, DrawnCells, LodChunk, LodFade, LodFadeState, LodKind, LodTerrain, drawn_range,
};

/// Geometry and material opened from one LOD NIF.
struct OpenedLod {
    /// Unfiltered mesh.
    mesh: NifMesh,

    /// Per-cell segments for object blocks.
    segments: Vec<NifSegment>,

    /// Node transform.
    transform: Transform,

    /// Material used by the chunk.
    material: Handle<StandardMaterial>,
}

/// Loads, filters, and spawns one LOD NIF without collision.
pub(super) fn spawn_lod(
    commands: &mut Commands,
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    request: super::LodRequest,
    fade_in: bool,
) -> bool {
    let super::LodRequest {
        path,
        extra,
        filter,
    } = request;
    let Some(opened) = open_lod(
        source,
        output,
        assets,
        &path,
        filter.kind == LodKind::Object,
    ) else {
        return false;
    };
    let indices = filtered_indices(&opened.mesh, &opened.segments, &filter);
    let filtered = filtered_mesh(&opened.mesh, indices, &filter);
    let (base_x, base_y) = filter.base();
    let origin = NifVector3::new(base_x as f32 * CELL_SIZE, base_y as f32 * CELL_SIZE, 0.0);
    let mut transform = opened.transform;
    // Some block NIFs carry their own root translation; anchor every chunk to
    // its cell origin so placement never doubles that translation.
    transform.translation = to_bevy(origin) + extra;

    let mut entity = commands.spawn((
        Mesh3d(assets.meshes.add(filtered)),
        MeshMaterial3d(opened.material),
        transform,
        LodTerrain,
        lod_fade(fade_in),
        LodChunk {
            path,
            mesh: opened.mesh,
            segments: opened.segments,
            base: filter.base(),
            level: filter.level(),
            kind: filter.kind,
            loaded: Arc::clone(filter.drawn()),
        },
    ));

    if fade_in {
        entity.insert(drawn_range(0));
    }

    true
}

/// Opens one LOD NIF and converts its material.
fn open_lod(
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    path: &str,
    alpha_test: bool,
) -> Option<OpenedLod> {
    let (asset_path, nif) = output.nif.open_model(
        source,
        &PlacedModel {
            path: path.to_string(),
            transform: Transform::default(),
        },
    )?;
    let scene = nif.scene();
    let shape = scene.shapes.values().next()?;
    let mesh = scene.meshes.get(&shape.mesh?)?;
    let converted = output.conversion.convert_nif(
        &asset_path,
        scene,
        source,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
    let material = converted.roots.first().and_then(first_material)?;

    if alpha_test && let Some(mut material) = assets.materials.get_mut(&material) {
        material.alpha_mode = AlphaMode::Mask(LOD_ALPHA_CUTOFF);
        material.double_sided = true;
    }

    Some(OpenedLod {
        mesh: mesh.clone(),
        segments: shape.segments.clone(),
        transform: to_bevy_transform(shape.world_transform),
        material,
    })
}

/// Re-filters one chunk in place after the loaded cell rectangle moves.
pub(crate) fn rebuild_chunk(
    commands: &mut Commands,
    entity: Entity,
    chunk: &LodChunk,
    loaded: &Arc<DrawnCells>,
    meshes: &mut Assets<Mesh>,
) {
    let filter = Filter {
        kind: chunk.kind,
        mask: ChunkMask::new(chunk.base, chunk.level, loaded),
    };
    let indices = filtered_indices(&chunk.mesh, &chunk.segments, &filter);
    let filtered = filtered_mesh(&chunk.mesh, indices, &filter);

    commands.entity(entity).insert(Mesh3d(meshes.add(filtered)));
}

/// Builds the chunk mesh, adding skirts to terrain.
fn filtered_mesh(mesh: &NifMesh, indices: Vec<u32>, filter: &Filter) -> Mesh {
    if filter.kind == LodKind::Terrain {
        mesh_from_indices_with_skirts(mesh, indices, skirt_depth(filter.level()))
    } else {
        mesh_from_indices(mesh, indices)
    }
}

/// Alpha cutoff for object LOD atlases.
///
/// The block meshes have no `NiAlphaProperty`; their atlas cuts towers, trees
/// and pylons out in the alpha channel.
const LOD_ALPHA_CUTOFF: f32 = 0.5;

/// The crossfade role of a new chunk.
fn lod_fade(fade_in: bool) -> LodFade {
    if fade_in {
        LodFade {
            state: LodFadeState::Entering,
            step: 0,
        }
    } else {
        LodFade {
            state: LodFadeState::Active,
            step: 16,
        }
    }
}

/// Terrain skirts hang this deep per cell of chunk side.
fn skirt_depth(level: i32) -> f32 {
    128.0 * level as f32
}

/// Returns the first standard material in a converted entity tree.
fn first_material(entity: &ConvertedEntity) -> Option<Handle<StandardMaterial>> {
    if let Some(mesh) = &entity.mesh {
        return Some(mesh.material.handle.clone());
    }

    entity.children.iter().find_map(first_material)
}

/// Builds the index list that survives the full-detail filter.
fn filtered_indices(mesh: &NifMesh, segments: &[NifSegment], filter: &Filter) -> Vec<u32> {
    if filter.kind == LodKind::Terrain {
        filtered_terrain(mesh, filter.base(), filter.drawn())
    } else {
        filtered_segments(
            segments,
            mesh,
            filter.base(),
            filter.level(),
            filter.drawn(),
        )
    }
}

/// Keeps only object segments whose cell is not loaded in full detail.
fn filtered_segments(
    segments: &[NifSegment],
    mesh: &NifMesh,
    base: (i32, i32),
    level: i32,
    drawn: &DrawnCells,
) -> Vec<u32> {
    if segments.is_empty() {
        return mesh.indices.clone();
    }

    let mut indices = Vec::new();

    for (index, segment) in segments.iter().enumerate() {
        let index = index as i32;
        // Segments run along Y first, then X: index = x * level + y.
        let cell = (base.0 + index / level, base.1 + index % level);

        if drawn.contains(cell.0, cell.1) {
            continue;
        }

        let start = usize::try_from(segment.start).unwrap_or(usize::MAX);
        let count = usize::try_from(segment.count).unwrap_or(0) * 3;
        let end = start.saturating_add(count).min(mesh.indices.len());

        if start < end {
            indices.extend_from_slice(&mesh.indices[start..end]);
        }
    }

    indices
}

/// Keeps only terrain triangles whose centroid cell is not loaded in full detail.
fn filtered_terrain(mesh: &NifMesh, base: (i32, i32), drawn: &DrawnCells) -> Vec<u32> {
    let mut indices = Vec::new();

    for triangle in mesh.indices.chunks_exact(3) {
        let Some(centroid) = triangle_centroid(mesh, triangle) else {
            continue;
        };
        let cell = (
            base.0 + (centroid.x / CELL_SIZE).floor() as i32,
            base.1 + (centroid.y / CELL_SIZE).floor() as i32,
        );

        if drawn.contains(cell.0, cell.1) {
            continue;
        }

        indices.extend_from_slice(triangle);
    }

    indices
}

/// Returns the game-space centroid of one triangle.
fn triangle_centroid(mesh: &NifMesh, triangle: &[u32]) -> Option<NifVector3> {
    let a = mesh.positions.get(usize::try_from(triangle[0]).ok()?)?;
    let b = mesh.positions.get(usize::try_from(triangle[1]).ok()?)?;
    let c = mesh.positions.get(usize::try_from(triangle[2]).ok()?)?;

    Some(NifVector3::new(
        (a.x + b.x + c.x) / 3.0,
        (a.y + b.y + c.y) / 3.0,
        (a.z + b.z + c.z) / 3.0,
    ))
}

#[cfg(test)]
mod tests {
    use openfnv_formats::nif::{NifSegment, NifShape, Transform};

    use super::*;

    fn shape(segments: Vec<NifSegment>) -> NifShape {
        NifShape {
            name: String::new(),
            local_transform: Transform::IDENTITY,
            world_transform: Transform::IDENTITY,
            mesh: None,
            material: None,
            properties: Vec::new(),
            has_vertex_colors: false,
            segments,
        }
    }

    fn mesh() -> NifMesh {
        NifMesh {
            positions: vec![
                NifVector3::new(0.0, 0.0, 0.0),
                NifVector3::new(1.0, 0.0, 0.0),
                NifVector3::new(0.0, 1.0, 0.0),
                NifVector3::new(4096.0, 0.0, 0.0),
                NifVector3::new(4096.0, 0.0, 0.0),
                NifVector3::new(4097.0, 0.0, 0.0),
                NifVector3::new(4096.0, 1.0, 0.0),
            ],
            indices: vec![0, 1, 2, 0, 1, 3, 4, 5, 6],
            ..Default::default()
        }
    }

    fn range() -> DrawnCells {
        DrawnCells::new([(0, 0)])
    }

    #[test]
    fn object_filter_drops_loaded_segments() {
        let shape = shape(vec![
            NifSegment {
                flags: 0,
                start: 0,
                count: 1,
            },
            NifSegment {
                flags: 0,
                start: 3,
                count: 1,
            },
        ]);
        let indices = filtered_segments(&shape.segments, &mesh(), (0, 0), 2, &range());

        assert_eq!(indices, vec![0, 1, 3]);
    }

    #[test]
    fn terrain_filter_drops_loaded_triangles() {
        let indices = filtered_terrain(&mesh(), (0, 0), &range());

        assert_eq!(indices, vec![4, 5, 6]);
    }
}
