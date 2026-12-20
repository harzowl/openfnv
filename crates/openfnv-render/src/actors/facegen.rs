//! FaceGen shape and texture sidecar caches and evaluation.

use std::collections::HashMap;
use std::sync::Arc;

use openfnv_assets::AssetSource;
use openfnv_core::{Direction, Position};
use openfnv_formats_facegen::{EgmFile, EgtFile, EgtTexture, Result as FaceGenResult};
use openfnv_formats_nif::Mesh as NifMesh;

/// Morphed model-space mesh positions and topology-recomputed normals.
pub(super) struct MorphedMesh {
    /// Morphed model-space vertex positions.
    pub(super) positions: Vec<Position>,

    /// Normals recomputed from the morphed triangle topology.
    pub(super) normals: Vec<Direction>,
}

/// Parsed FaceGen sidecars shared by actor parts during one cell build.
#[derive(Default)]
pub(super) struct FaceGenCache {
    /// Parsed `.egm` shape bases or cached misses keyed by archive path.
    egm: HashMap<String, Option<Arc<EgmFile>>>,

    /// Parsed `.egt` texture bases or cached misses keyed by archive path.
    egt: HashMap<String, Option<Arc<EgtFile>>>,
}

impl FaceGenCache {
    /// Loads and caches one shape-morph sidecar.
    fn egm(&mut self, source: &AssetSource, path: &str) -> Option<Arc<EgmFile>> {
        cached(&mut self.egm, source, path, EgmFile::parse)
    }

    /// Loads and caches one texture-morph sidecar.
    fn egt(&mut self, source: &AssetSource, path: &str) -> Option<Arc<EgtFile>> {
        cached(&mut self.egt, source, path, EgtFile::parse)
    }
}

/// Loads one parsed FaceGen sidecar into a cache with miss retention.
fn cached<T>(
    map: &mut HashMap<String, Option<Arc<T>>>,
    source: &AssetSource,
    path: &str,
    parse: impl Fn(&[u8]) -> FaceGenResult<T>,
) -> Option<Arc<T>> {
    if let Some(cached) = map.get(path) {
        return cached.clone();
    }

    let parsed = source
        .read_model(path)
        .and_then(|bytes| match parse(&bytes) {
            Ok(file) => Some(Arc::new(file)),
            Err(error) => {
                tracing::warn!(path, %error, "actor FaceGen sidecar failed to parse");

                None
            }
        });

    map.insert(path.to_string(), parsed.clone());

    parsed
}

/// Applies FaceGen shape modes from a model's `.egm` sidecar to one mesh.
pub(super) fn shape_morphed_mesh(
    source: &openfnv_assets::AssetSource,
    model_path: &str,
    mesh: &NifMesh,
    symmetric: &[f32],
    asymmetric: &[f32],
    cache: &mut FaceGenCache,
) -> Option<MorphedMesh> {
    if !has_weight(symmetric) && !has_weight(asymmetric) {
        return None;
    }

    let path = sidecar_path(model_path, ".egm")?;
    let egm = cache.egm(source, &path)?;
    let positions = egm.morphed_positions(&mesh.geometry.positions, symmetric, asymmetric);
    let normals = recomputed_normals(&positions, &mesh.geometry.indices, &mesh.geometry.normals);

    Some(MorphedMesh { positions, normals })
}

/// Generates a skin modulation texture from a model's `.egt` sidecar.
pub(super) fn skin_modulation_for_model(
    source: &AssetSource,
    model_path: &str,
    coordinates: &[f32],
    cache: &mut FaceGenCache,
) -> Option<EgtTexture> {
    if !has_weight(coordinates) {
        return None;
    }

    let path = sidecar_path(model_path, ".egt")?;

    skin_modulation_for_path(source, &path, coordinates, cache)
}

/// Generates a skin modulation texture from an explicit `.egt` archive path.
pub(super) fn skin_modulation_for_path(
    source: &AssetSource,
    path: &str,
    coordinates: &[f32],
    cache: &mut FaceGenCache,
) -> Option<EgtTexture> {
    if !has_weight(coordinates) {
        return None;
    }

    let egt = cache.egt(source, path)?;

    Some(egt.texture(coordinates))
}

/// Returns whether a FaceGen coordinate list has a finite non-zero weight.
fn has_weight(values: &[f32]) -> bool {
    values
        .iter()
        .any(|value| value.is_finite() && *value != 0.0)
}

/// Recomputes area-weighted vertex normals from morphed triangle positions.
pub(super) fn recomputed_normals(
    positions: &[Position],
    indices: &[u32],
    authored: &[Direction],
) -> Vec<Direction> {
    let mut sums = vec![Direction::new(0.0, 0.0, 0.0); positions.len()];

    for triangle in indices.as_chunks::<3>().0 {
        let (Some(a), Some(b), Some(c)) = (
            position_at(positions, triangle[0]),
            position_at(positions, triangle[1]),
            position_at(positions, triangle[2]),
        ) else {
            continue;
        };
        let ab = a.offset_to(b);
        let ac = a.offset_to(c);
        let normal = Direction::new(
            ab.y * ac.z - ab.z * ac.y,
            ab.z * ac.x - ab.x * ac.z,
            ab.x * ac.y - ab.y * ac.x,
        );

        for index in triangle {
            if let Some(sum) = usize::try_from(*index)
                .ok()
                .and_then(|index| sums.get_mut(index))
            {
                sum.x += normal.x;
                sum.y += normal.y;
                sum.z += normal.z;
            }
        }
    }

    sums.into_iter()
        .enumerate()
        .map(|(index, sum)| {
            let length_sq = sum.x * sum.x + sum.y * sum.y + sum.z * sum.z;

            if length_sq > 1.0e-12 {
                sum.normalized()
            } else {
                authored
                    .get(index)
                    .copied()
                    .unwrap_or(Direction::new(0.0, 1.0, 0.0))
                    .normalized()
            }
        })
        .collect()
}

/// Returns one vertex position by triangle index.
fn position_at(positions: &[Position], index: u32) -> Option<Position> {
    usize::try_from(index)
        .ok()
        .and_then(|index| positions.get(index).copied())
}

/// Replaces a `.nif` model path's extension with one FaceGen sidecar suffix.
pub(super) fn sidecar_path(model_path: &str, extension: &str) -> Option<String> {
    let lower = model_path.to_ascii_lowercase();

    if !lower.ends_with(".nif") {
        return None;
    }

    let mut path = model_path[..model_path.len() - 4].to_string();

    path.push_str(extension);

    Some(path)
}
