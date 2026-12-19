//! Per-phoneme FaceGen `.tri` morph application for actor head parts.

use std::sync::Arc;

use openfnv_assets::AssetSource;
use openfnv_core::{Offset, Position};
use openfnv_formats_facegen::TriFile;
use openfnv_game::{LipWeights, PhonemeChannel};

/// Bound differential morph deltas for one lip phoneme channel.
struct MorphTarget {
    /// Lip channel driving this differential morph.
    channel: PhonemeChannel,

    /// Per-vertex model-space offsets for this morph.
    deltas: Vec<Offset>,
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
        let frame = synthetic_lip(aah_weight(0.5));
        let lip = openfnv_game::LipSync::decode(&frame).expect("decode lip");
        weights = lip.weights_at(openfnv_core::Seconds::ZERO);

        let morphed = morphs
            .morphed_positions(&[Position::ZERO], &weights)
            .expect("morphed");

        assert!((morphed[0].x - 0.5).abs() < 0.001);
        assert!((morphed[0].y + 1.0).abs() < 0.001);
        assert!((morphed[0].z - 1.5).abs() < 0.001);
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
