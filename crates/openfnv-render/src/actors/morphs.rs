//! Per-phoneme FaceGen `.tri` morph application for actor head parts.

use std::sync::Arc;

use openfnv_assets::AssetSource;
use openfnv_core::{Direction, Offset, Position};
use openfnv_formats_facegen::TriFile;
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_game::{LipWeights, PhonemeChannel};

/// Bound differential morph deltas for one lip phoneme channel.
struct MorphTarget {
    /// Lip channel driving this differential morph.
    channel: PhonemeChannel,

    /// Per-vertex model-space offsets for this morph.
    deltas: Vec<Offset>,
}

/// Morphed model-space mesh positions and topology-recomputed normals.
pub(super) struct MorphedMesh {
    /// Morphed model-space vertex positions.
    pub(super) positions: Vec<Position>,

    /// Normals recomputed from the morphed triangle topology.
    pub(super) normals: Vec<Direction>,
}

/// Loaded facial morph targets for one actor head or mouth mesh.
pub(crate) struct FaceMorphs {
    /// Vertex count required by every target in this set.
    vertex_count: usize,

    /// Phoneme morphs supported by the mesh.
    targets: Vec<MorphTarget>,
}

impl FaceMorphs {
    /// Loads the companion `.tri` sidecar for a model path when present.
    pub(super) fn load(
        source: &AssetSource,
        model_path: &str,
        vertex_count: usize,
    ) -> Option<Arc<Self>> {
        let tri_path = tri_path_for(model_path)?;
        let bytes = source.read_model(&tri_path)?;
        let tri = match TriFile::parse(&bytes) {
            Ok(tri) => tri,
            Err(error) => {
                tracing::warn!(path = tri_path, %error, "actor morph sidecar failed to parse");

                return None;
            }
        };

        if tri.vertex_count() != vertex_count {
            tracing::warn!(
                path = tri_path,
                model = model_path,
                tri_vertices = tri.vertex_count(),
                mesh_vertices = vertex_count,
                "actor morph sidecar vertex count mismatch"
            );

            return None;
        }

        let mut targets = Vec::new();

        for label in tri.morph_labels() {
            let Some(channel) = phoneme_for_label(label) else {
                continue;
            };
            let Some(deltas) = tri.morph(label) else {
                continue;
            };

            targets.push(MorphTarget {
                channel,
                deltas: deltas.to_vec(),
            });
        }

        if targets.is_empty() {
            return None;
        }

        Some(Arc::new(Self {
            vertex_count,
            targets,
        }))
    }

    /// Applies active phoneme morphs and recomputes normals from the morphed triangles.
    pub(super) fn morphed_mesh(
        &self,
        source: &NifMesh,
        weights: &LipWeights,
    ) -> Option<MorphedMesh> {
        let positions = self.morphed_positions(&source.geometry.positions, weights)?;
        let normals = recomputed_normals(
            &positions,
            &source.geometry.indices,
            &source.geometry.normals,
        );

        Some(MorphedMesh { positions, normals })
    }

    /// Applies active phoneme weights to base positions when any weight is set.
    pub(super) fn morphed_positions(
        &self,
        base: &[Position],
        weights: &LipWeights,
    ) -> Option<Vec<Position>> {
        if base.len() != self.vertex_count {
            return None;
        }

        let active: Vec<(f32, &[Offset])> = self
            .targets
            .iter()
            .filter_map(|target| {
                let weight = weights.phoneme(target.channel).clamp(0.0, 1.0);

                (weight > 1.0e-5).then_some((weight, target.deltas.as_slice()))
            })
            .collect();

        if active.is_empty() {
            return None;
        }

        let mut positions = base.to_vec();

        for (weight, deltas) in active {
            for (position, delta) in positions.iter_mut().zip(deltas) {
                position.x += delta.x * weight;
                position.y += delta.y * weight;
                position.z += delta.z * weight;
            }
        }

        Some(positions)
    }
}

/// Recomputes area-weighted vertex normals from morphed triangle positions.
fn recomputed_normals(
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

/// Converts a `.nif` model path into its companion `.tri` path.
fn tri_path_for(model_path: &str) -> Option<String> {
    let lower = model_path.to_ascii_lowercase();

    if !lower.ends_with(".nif") {
        return None;
    }

    let mut path = model_path[..model_path.len() - 4].to_string();

    path.push_str(".tri");

    Some(path)
}

/// Maps one `.tri` speech label to its `.lip` phoneme channel.
pub(super) fn phoneme_for_label(label: &str) -> Option<PhonemeChannel> {
    match label.to_ascii_lowercase().as_str() {
        "aah" => Some(PhonemeChannel::Aah),
        "bigaah" => Some(PhonemeChannel::BigAah),
        "bmp" => Some(PhonemeChannel::Bmp),
        "chjsh" => Some(PhonemeChannel::ChJSh),
        "dst" => Some(PhonemeChannel::Dst),
        "ee" | "eee" => Some(PhonemeChannel::Eee),
        "eh" => Some(PhonemeChannel::Eh),
        "fv" => Some(PhonemeChannel::Fv),
        "i" => Some(PhonemeChannel::I),
        "k" => Some(PhonemeChannel::K),
        "n" => Some(PhonemeChannel::N),
        "oh" => Some(PhonemeChannel::Oh),
        "oohq" => Some(PhonemeChannel::OohQ),
        "r" => Some(PhonemeChannel::R),
        "th" => Some(PhonemeChannel::Th),
        "w" => Some(PhonemeChannel::W),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_speech_labels_and_applies_phoneme_deltas() {
        assert_eq!(phoneme_for_label("Ee"), Some(PhonemeChannel::Eee));
        assert_eq!(phoneme_for_label("BMP"), Some(PhonemeChannel::Bmp));
        assert_eq!(phoneme_for_label("Anger"), None);

        let morphs = FaceMorphs {
            vertex_count: 1,
            targets: vec![MorphTarget {
                channel: PhonemeChannel::Aah,
                deltas: vec![Offset {
                    x: 1.0,
                    y: -2.0,
                    z: 3.0,
                }],
            }],
        };
        let mut weights = LipWeights::default();

        assert!(
            morphs
                .morphed_positions(&[Position::ZERO], &weights)
                .is_none()
        );

        // LipWeights has no direct setter; sample a synthetic frame via decode.
        weights = aah_weights(0.5);

        let morphed = morphs
            .morphed_positions(&[Position::ZERO], &weights)
            .expect("morphed");

        assert!((morphed[0].x - 0.5).abs() < 0.001);
        assert!((morphed[0].y + 1.0).abs() < 0.001);
        assert!((morphed[0].z - 1.5).abs() < 0.001);
    }

    #[test]
    fn recomputes_normals_for_morphed_triangles_and_keeps_fallbacks() {
        let mesh = NifMesh {
            name: None,
            world: openfnv_core::TransformMatrix::IDENTITY,
            geometry: openfnv_formats_nif::GeometryData {
                positions: vec![
                    Position::new(0.0, 0.0, 0.0),
                    Position::new(2.0, 0.0, 0.0),
                    Position::new(0.0, 2.0, 0.0),
                ],
                normals: vec![Direction::new(0.0, 0.0, 1.0); 3],
                indices: vec![0, 1, 2],
                ..openfnv_formats_nif::GeometryData::default()
            },
            material: openfnv_formats_nif::Material::default(),
            segments: Vec::new(),
            skin: None,
        };
        let morphs = FaceMorphs {
            vertex_count: 3,
            targets: vec![MorphTarget {
                channel: PhonemeChannel::Aah,
                deltas: vec![Offset::ZERO, Offset::ZERO, Offset::new(0.0, 0.0, 2.0)],
            }],
        };
        let weights = aah_weights(1.0);
        let morphed = morphs.morphed_mesh(&mesh, &weights).expect("morphed mesh");
        let expected = Direction::new(0.0, -1.0, 1.0).normalized();

        assert!((morphed.positions[2].z - 2.0).abs() < 1e-5);
        assert!(morphed.normals.iter().all(|normal| {
            normal.x * expected.x + normal.y * expected.y + normal.z * expected.z > 0.999
        }));
        assert!(morphed.normals[0] != Direction::new(0.0, 0.0, 1.0));

        let fallback = recomputed_normals(
            &[Position::ZERO, Position::ZERO, Position::ZERO],
            &[0, 1, 2],
            &[Direction::new(0.0, 1.0, 0.0); 3],
        );

        assert_eq!(fallback[0], Direction::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn retail_head_morph_recomputes_normals_when_available() {
        let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
            return;
        };
        let Some(parent) = path.parent() else {
            return;
        };
        let Ok(assets) = AssetSource::open(parent) else {
            return;
        };
        let cache = openfnv_models::ModelCache::default();
        let Some(model) = cache.model(&assets, r"Characters\Head\headhuman.nif") else {
            return;
        };
        let mesh = &model.scene().expect("head scene").meshes[0];
        let morphs = FaceMorphs::load(
            &assets,
            r"Characters\Head\headhuman.nif",
            mesh.geometry.positions.len(),
        )
        .expect("head morphs");
        let weights = aah_weights(1.0);
        let morphed = morphs.morphed_mesh(mesh, &weights).expect("morphed mesh");
        let changed = morphed
            .normals
            .iter()
            .zip(&mesh.geometry.normals)
            .filter(|(morphed, authored)| {
                (morphed.x - authored.x).abs()
                    + (morphed.y - authored.y).abs()
                    + (morphed.z - authored.z).abs()
                    > 0.01
            })
            .count();

        assert!(changed > 100, "changed morph normals: {changed}");
        assert!(morphed.normals.iter().all(|normal| {
            let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
            (length - 1.0).abs() < 1e-3
        }));
    }

    fn aah_weights(value: f32) -> LipWeights {
        let frame = synthetic_lip(aah_weight(value));
        let lip = openfnv_game::LipSync::decode(&frame).expect("decode lip");

        lip.weights_at(openfnv_core::Seconds::ZERO)
    }

    fn aah_weight(value: f32) -> Vec<f32> {
        let mut values = vec![0.0f32; 33];

        values[0] = value;

        values
    }

    fn synthetic_lip(tail: Vec<f32>) -> Vec<u8> {
        let payload_len = 8 + 33 * 4;
        let mut payload = Vec::with_capacity(payload_len);

        payload.extend_from_slice(&1u32.to_le_bytes());
        payload.extend_from_slice(&(-1i32).to_le_bytes());

        for value in tail {
            payload.extend_from_slice(&value.to_le_bytes());
        }

        let mut bytes = Vec::new();

        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&payload);

        bytes
    }
}
