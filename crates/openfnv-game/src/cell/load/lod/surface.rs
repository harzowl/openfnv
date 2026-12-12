//! Filtering and spawning one LOD mesh.

use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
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

use super::types::{DrawnCells, LodChunk, LodFade, LodFadeState, LodKind, LodTerrain};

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
    shared: crate::cell::load::terrain_lod::SpawnResources<'_, '_>,
    fade_in: bool,
    request: super::LodRequest,
) -> bool {
    if request.generated.is_some() {
        return crate::cell::load::terrain_lod::spawn_generated(commands, shared, request);
    }

    spawn_shipped(commands, shared, fade_in, request)
}

/// Spawns a shipped LOD NIF request.
fn spawn_shipped(
    commands: &mut Commands,
    resources: crate::cell::load::terrain_lod::SpawnResources<'_, '_>,
    fade_in: bool,
    request: super::LodRequest,
) -> bool {
    let crate::cell::load::terrain_lod::SpawnResources {
        source,
        output,
        assets,
        ..
    } = resources;
    let super::LodRequest {
        path,
        extra,
        filter,
        ..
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
    let transform = chunk_transform(&filter, extra, opened.transform);
    let (state, original_mode, original_alpha) = fade_state(assets, &opened.material, fade_in);

    commands.spawn((
        Mesh3d(assets.meshes.add(filtered)),
        MeshMaterial3d(opened.material),
        // LOD skirts are gap fillers; they must not throw square shadows.
        NotShadowCaster,
        transform,
        LodTerrain,
        LodFade {
            state,
            participating: false,
            original_mode,
            original_alpha,
        },
        LodChunk {
            path,
            base: filter.base(),
            level: filter.level(),
            kind: filter.kind,
            loaded: Arc::clone(filter.drawn()),
        },
    ));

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
        // A chunk may have been despawned mid-fade; reset the baseline before
        // this spawn decides whether to fade again.
        material.base_color.set_alpha(1.0);
    }

    clamp_lod_samplers(&material, &assets.materials, &mut assets.images);

    Some(OpenedLod {
        mesh: mesh.clone(),
        segments: shape.segments.clone(),
        transform: to_bevy_transform(shape.world_transform),
        material,
    })
}

/// Anchors one LOD chunk to its cell origin.
fn chunk_transform(filter: &Filter, extra: Vec3, mut transform: Transform) -> Transform {
    let (base_x, base_y) = filter.base();
    let origin = NifVector3::new(base_x as f32 * CELL_SIZE, base_y as f32 * CELL_SIZE, 0.0);
    // Some block NIFs carry their own root translation; anchoring to the cell
    // origin keeps placement from doubling that translation.
    transform.translation = to_bevy(origin) + extra;

    transform
}

/// Returns a chunk's fade role and the material state to restore later.
fn fade_state(
    assets: &mut AssetWorld,
    material: &Handle<StandardMaterial>,
    fade_in: bool,
) -> (LodFadeState, AlphaMode, f32) {
    let (mode, alpha) = material_state(assets, material);

    if !fade_in {
        return (LodFadeState::Active, mode, alpha);
    }

    if let Some(mut material) = assets.materials.get_mut(material) {
        material.alpha_mode = AlphaMode::Blend;
        material.base_color.set_alpha(0.0);
    }

    (LodFadeState::Entering, mode, alpha)
}

/// Returns a material's face mode and base alpha.
fn material_state(assets: &AssetWorld, handle: &Handle<StandardMaterial>) -> (AlphaMode, f32) {
    assets
        .materials
        .get(handle)
        .map(|material| (material.alpha_mode, material.base_color.alpha()))
        .unwrap_or((AlphaMode::Opaque, 1.0))
}

/// Builds the chunk mesh, adding skirts to terrain.
fn filtered_mesh(mesh: &NifMesh, indices: Vec<u32>, filter: &Filter) -> Mesh {
    if filter.kind == LodKind::Terrain {
        let mut built = mesh_from_indices_with_skirts(mesh, indices, skirt_depth(filter.level()));
        flatten_terrain_normals(&mut built);
        inset_terrain_uvs(&mut built);

        if let Err(error) = built.generate_tangents() {
            warn!(%error, "LOD terrain tangents could not be generated");
        }

        built
    } else {
        mesh_from_indices(mesh, indices)
    }
}

/// Replaces the baked LOD normals with an up normal.
///
/// The original landscape LOD shader lights the chunk from its normal map, not
/// its vertex normals. A chunk's perimeter vertices are authored with almost
/// horizontal normals, which makes every edge look like a dark square. Up
/// normals keep the edges continuous while the normal map supplies the relief.
fn flatten_terrain_normals(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    else {
        return;
    };

    for normal in normals {
        *normal = [0.0, 1.0, 0.0];
    }
}

/// Keeps LOD terrain sampling inside the baked chunk texture.
///
/// The original shader maps `t0` through `127/128 * t0 + 1/256`, which drops
/// the one-texel dark border the LOD bake leaves at each chunk edge. Our mesh
/// UVs are the raw 0..1 NIF values, so apply the same inset here.
fn inset_terrain_uvs(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    else {
        return;
    };

    for uv in uvs {
        uv[0] = uv[0] * (127.0 / 128.0) + 1.0 / 256.0;
        uv[1] = uv[1] * (127.0 / 128.0) + 1.0 / 256.0;
    }
}

/// Clamps LOD chunk textures instead of wrapping their baked border.
fn clamp_lod_samplers(
    material: &Handle<StandardMaterial>,
    materials: &Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let Some(material) = materials.get(material) else {
        return;
    };
    let handles = [
        material.base_color_texture.clone(),
        material.normal_map_texture.clone(),
    ];

    for handle in handles.into_iter().flatten() {
        let Some(mut image) = images.get_mut(&handle) else {
            continue;
        };

        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            address_mode_w: ImageAddressMode::ClampToEdge,
            anisotropy_clamp: 8,
            ..ImageSamplerDescriptor::linear()
        });
    }
}

/// Alpha cutoff for object LOD atlases.
///
/// The block meshes have no `NiAlphaProperty`; their atlas cuts towers, trees
/// and pylons out in the alpha channel.
const LOD_ALPHA_CUTOFF: f32 = 0.5;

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
pub(crate) fn filtered_terrain(mesh: &NifMesh, base: (i32, i32), drawn: &DrawnCells) -> Vec<u32> {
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
