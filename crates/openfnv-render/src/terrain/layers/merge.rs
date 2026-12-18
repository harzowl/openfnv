//! Merges duplicate texture paths and normalizes one quadrant's layer weights.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::{Quadrant, VertexWeight};

use super::QuadrantSource;

/// Alpha layer slots in one quadrant.
const ALPHA_LAYER_SLOTS: usize = 6;

/// One layer in a merged quadrant.
#[derive(Debug, Clone)]
pub(super) struct MergedLayer {
    /// Resolved texture path key, or the form ID when its path is unknown.
    pub(super) key: LayerKey,

    /// Representative texture form ID.
    pub(super) texture: FormId,

    /// Per-vertex weight in the quadrant's 17 by 17 grid.
    weights: Vec<f32>,
}

/// Merged layers for one quadrant.
#[derive(Debug, Clone)]
pub(super) struct MergedQuadrant {
    /// Base layer followed by active alpha layers.
    pub(super) layers: Vec<MergedLayer>,
}

impl MergedQuadrant {
    /// Returns non-zero layers at one quadrant vertex.
    pub(super) fn vertex_layers(
        &self,
        vertex: usize,
    ) -> impl Iterator<Item = (&LayerKey, FormId, f32)> {
        self.layers.iter().filter_map(move |layer| {
            let weight = layer.weights.get(vertex).copied().unwrap_or(0.0);

            (weight != 0.0).then_some((&layer.key, layer.texture, weight))
        })
    }
}

/// Identity used to merge textures that name the same file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum LayerKey {
    /// Case-insensitive archive path.
    Path {
        /// Lower-case texture path.
        path: String,
    },

    /// Fallback for a texture whose path is unknown.
    Texture {
        /// Raw texture form value.
        raw: u32,
    },
}

/// Raw layer columns before duplicate merging and weight normalization.
struct LayerSlots {
    /// Texture form for each alpha slot.
    textures: [Option<FormId>; ALPHA_LAYER_SLOTS],

    /// Merge key for each alpha slot.
    keys: [Option<LayerKey>; ALPHA_LAYER_SLOTS],

    /// Per-vertex weights for each alpha slot.
    weights: [Vec<f32>; ALPHA_LAYER_SLOTS],
}

impl LayerSlots {
    /// Collects sparse alpha layers into their six fixed slots.
    fn collect(source: &QuadrantSource, texture_paths: &BTreeMap<FormId, String>) -> Self {
        let samples = Quadrant::sample_count();
        let mut slots = Self {
            textures: [None; ALPHA_LAYER_SLOTS],
            keys: std::array::from_fn(|_| None),
            weights: std::array::from_fn(|_| vec![0.0f32; samples]),
        };

        for layer in &source.alphas {
            let Ok(slot) = usize::try_from(layer.layer) else {
                continue;
            };

            if slot >= ALPHA_LAYER_SLOTS {
                continue;
            }

            slots.textures[slot] = Some(layer.texture);
            slots.keys[slot] = Some(layer_key(layer.texture, texture_paths));

            for weight in &layer.weights {
                set_weight(&mut slots.weights[slot], weight);
            }
        }

        slots
    }

    /// Merges alpha slots whose texture paths match.
    fn merge_duplicates(&mut self) {
        for alpha in 0..ALPHA_LAYER_SLOTS {
            let Some(key) = self.keys[alpha].clone() else {
                continue;
            };

            for other in 0..ALPHA_LAYER_SLOTS {
                if alpha != other && self.keys[other].as_ref() == Some(&key) {
                    self.merge_slot(alpha, other);
                }
            }
        }
    }

    /// Moves one duplicate slot's weights into the surviving slot.
    fn merge_slot(&mut self, target: usize, source: usize) {
        for sample in 0..Quadrant::sample_count() {
            self.weights[target][sample] += self.weights[source][sample];
            self.weights[source][sample] = 0.0;
        }

        self.keys[source] = None;
        self.textures[source] = None;
    }

    /// Drops alpha layers whose texture matches the quadrant base.
    fn remove_base(&mut self, base_key: Option<&LayerKey>) {
        for alpha in 0..ALPHA_LAYER_SLOTS {
            if self.keys[alpha].as_ref() != base_key {
                continue;
            }

            self.weights[alpha].fill(0.0);
            self.keys[alpha] = None;
            self.textures[alpha] = None;
        }
    }

    /// Builds the base and surviving alpha layers with normalized weights.
    fn into_layers(mut self, base_texture: FormId, base_key: LayerKey) -> Vec<MergedLayer> {
        let samples = Quadrant::sample_count();
        let mut base_weights = vec![0.0f32; samples];

        for sample in 0..samples {
            normalize_sample(&mut self.weights, &self.keys, sample, &mut base_weights);
        }

        let mut layers = vec![MergedLayer {
            key: base_key,
            texture: base_texture,
            weights: base_weights,
        }];

        for slot in 0..ALPHA_LAYER_SLOTS {
            let (Some(key), Some(texture)) = (self.keys[slot].take(), self.textures[slot].take())
            else {
                continue;
            };

            layers.push(MergedLayer {
                key,
                texture,
                weights: std::mem::take(&mut self.weights[slot]),
            });
        }

        layers
    }
}

/// Merges duplicate paths, removes base duplicates and normalizes layer weights.
pub(super) fn merge_quadrant(
    source: &QuadrantSource,
    texture_paths: &BTreeMap<FormId, String>,
) -> MergedQuadrant {
    let mut slots = LayerSlots::collect(source, texture_paths);
    let base_key = source.base.map(|texture| layer_key(texture, texture_paths));

    slots.merge_duplicates();
    slots.remove_base(base_key.as_ref());

    let base_texture = source.base.unwrap_or_else(|| FormId::from_raw(0));
    let base_key = base_key.unwrap_or_else(|| layer_key(base_texture, texture_paths));
    let layers = slots.into_layers(base_texture, base_key);

    MergedQuadrant { layers }
}

/// Normalizes one sample's alpha weights and writes its base residual weight.
fn normalize_sample(
    slots: &mut [Vec<f32>; ALPHA_LAYER_SLOTS],
    keys: &[Option<LayerKey>; ALPHA_LAYER_SLOTS],
    sample: usize,
    base_weights: &mut [f32],
) {
    let total: f32 = (0..ALPHA_LAYER_SLOTS)
        .filter(|slot| keys[*slot].is_some())
        .map(|slot| slots[slot][sample])
        .sum();

    if total > 1.0 {
        for slot in 0..ALPHA_LAYER_SLOTS {
            if keys[slot].is_some() {
                slots[slot][sample] /= total;
            }
        }
    }

    base_weights[sample] = (1.0 - total).clamp(0.0, 1.0);
}

/// Writes one sparse weight to a layer column, matching the original threshold.
fn set_weight(weights: &mut [f32], weight: &VertexWeight) {
    let Some(slot) = weights.get_mut(weight.vertex as usize) else {
        return;
    };

    *slot = if weight.opacity > 0.0 {
        weight.opacity
    } else {
        0.0
    };
}

/// Returns the merge identity for a texture form.
fn layer_key(texture: FormId, texture_paths: &BTreeMap<FormId, String>) -> LayerKey {
    match texture_paths.get(&texture) {
        Some(path) => LayerKey::Path {
            path: path.to_ascii_lowercase(),
        },
        None => LayerKey::Texture { raw: texture.raw() },
    }
}
