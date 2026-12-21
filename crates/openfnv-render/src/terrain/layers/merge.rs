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

/// Non-zero blend weight sampled at one terrain vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LayerWeight {
    /// Blend weight in the zero-to-one range.
    value: f32,
}

impl LayerWeight {
    /// Builds a non-zero layer weight, returning `None` for zero samples.
    #[must_use]
    pub(super) fn new(value: f32) -> Option<Self> {
        (value != 0.0).then_some(Self { value })
    }

    /// Returns the numeric blend weight.
    #[must_use]
    pub(super) const fn value(self) -> f32 {
        self.value
    }
}

/// One non-zero layer weight sampled at a quadrant vertex.
pub(super) struct VertexLayer<'a> {
    /// Merged texture identity used for palette lookup.
    pub(super) key: &'a LayerKey,

    /// Representative texture form ID for the layer.
    pub(super) texture: FormId,

    /// Per-vertex blend weight, guaranteed non-zero by the iterator.
    pub(super) weight: LayerWeight,
}

impl MergedQuadrant {
    /// Returns non-zero layers at one quadrant vertex.
    pub(super) fn vertex_layers(
        &self,
        vertex: usize,
    ) -> impl Iterator<Item = VertexLayer<'_>> + '_ {
        self.layers.iter().filter_map(move |layer| {
            let weight = layer.weights.get(vertex).copied().unwrap_or(0.0);
            let weight = LayerWeight::new(weight)?;

            Some(VertexLayer {
                key: &layer.key,
                texture: layer.texture,
                weight,
            })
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

/// One raw alpha layer slot before duplicate merging and weight normalization.
struct LayerSlot {
    /// Texture form for this alpha slot, or `None` when the slot is unused.
    texture: Option<FormId>,

    /// Merge key for this alpha slot, or `None` when the slot is unused.
    key: Option<LayerKey>,

    /// Per-vertex weights for this alpha slot, zero for unused samples.
    weights: Vec<f32>,
}

/// Raw layer slots before duplicate merging and weight normalization.
struct LayerSlots {
    /// Six fixed alpha slots in source layer order.
    slots: Vec<LayerSlot>,
}

impl LayerSlots {
    /// Collects sparse alpha layers into their six fixed slots.
    fn collect(source: &QuadrantSource, texture_paths: &BTreeMap<FormId, String>) -> Self {
        let samples = Quadrant::sample_count();
        let mut slots = Self {
            slots: (0..ALPHA_LAYER_SLOTS)
                .map(|_| LayerSlot {
                    texture: None,
                    key: None,
                    weights: vec![0.0f32; samples],
                })
                .collect(),
        };

        for layer in &source.alphas {
            let Ok(slot) = usize::try_from(layer.layer) else {
                continue;
            };

            let Some(target) = slots.slots.get_mut(slot) else {
                continue;
            };

            target.texture = Some(layer.texture);
            target.key = Some(layer_key(layer.texture, texture_paths));

            for weight in &layer.weights {
                set_weight(&mut target.weights, weight);
            }
        }

        slots
    }

    /// Merges alpha slots whose texture paths match.
    fn merge_duplicates(&mut self) {
        for alpha in 0..ALPHA_LAYER_SLOTS {
            let Some(key) = self.slots.get(alpha).and_then(|slot| slot.key.clone()) else {
                continue;
            };

            for other in 0..ALPHA_LAYER_SLOTS {
                if alpha != other
                    && self
                        .slots
                        .get(other)
                        .is_some_and(|slot| slot.key.as_ref() == Some(&key))
                {
                    self.merge_slot(alpha, other);
                }
            }
        }
    }

    /// Moves one duplicate slot's weights into the surviving slot.
    fn merge_slot(&mut self, target: usize, source: usize) {
        for sample in 0..Quadrant::sample_count() {
            self.slots[target].weights[sample] += self.slots[source].weights[sample];
            self.slots[source].weights[sample] = 0.0;
        }

        self.slots[source].key = None;
        self.slots[source].texture = None;
    }

    /// Drops alpha layers whose texture matches the quadrant base.
    fn remove_base(&mut self, base_key: Option<&LayerKey>) {
        for slot in &mut self.slots {
            if slot.key.as_ref() != base_key {
                continue;
            }

            slot.weights.fill(0.0);
            slot.key = None;
            slot.texture = None;
        }
    }

    /// Builds the base and surviving alpha layers with normalized weights.
    fn into_layers(mut self, base_texture: FormId, base_key: LayerKey) -> Vec<MergedLayer> {
        let samples = Quadrant::sample_count();
        let mut base_weights = vec![0.0f32; samples];

        for sample in 0..samples {
            normalize_sample(&mut self.slots, sample, &mut base_weights);
        }

        let mut layers = vec![MergedLayer {
            key: base_key,
            texture: base_texture,
            weights: base_weights,
        }];

        for slot in &mut self.slots {
            let (Some(key), Some(texture)) = (slot.key.take(), slot.texture.take()) else {
                continue;
            };

            layers.push(MergedLayer {
                key,
                texture,
                weights: std::mem::take(&mut slot.weights),
            });
        }

        layers
    }
}

impl QuadrantSource {
    /// Merges duplicate paths, removes base duplicates and normalizes layer weights.
    pub(super) fn merge(&self, texture_paths: &BTreeMap<FormId, String>) -> MergedQuadrant {
        let mut slots = LayerSlots::collect(self, texture_paths);
        let base_key = self.base.map(|texture| layer_key(texture, texture_paths));

        slots.merge_duplicates();
        slots.remove_base(base_key.as_ref());

        let base_texture = self.base.unwrap_or_else(|| FormId::from_raw(0));
        let base_key = base_key.unwrap_or_else(|| layer_key(base_texture, texture_paths));
        let layers = slots.into_layers(base_texture, base_key);

        MergedQuadrant { layers }
    }
}

/// Normalizes one sample's alpha weights and writes its base residual weight.
fn normalize_sample(slots: &mut [LayerSlot], sample: usize, base_weights: &mut [f32]) {
    let total: f32 = slots
        .iter()
        .filter(|slot| slot.key.is_some())
        .map(|slot| slot.weights[sample])
        .sum();

    if total > 1.0 {
        for slot in slots {
            if slot.key.is_some() {
                slot.weights[sample] /= total;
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
