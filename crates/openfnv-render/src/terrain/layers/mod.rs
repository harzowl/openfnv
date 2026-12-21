//! Landscape layer selection and blending weights.
//!
//! Each landscape quadrant supplies a base texture and up to six sparse alpha
//! layers. The original merges duplicate texture paths, drops alpha layers
//! that duplicate the base, normalizes over-full weight sums, and blends the
//! remaining textures with per-vertex weights. Shared quadrant and cell
//! boundaries are sampled from their south-west owner so both meeting meshes
//! produce the same layer stack there.

mod merge;
mod resolve;

use std::collections::{BTreeMap, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};

use openfnv_core::FormId;
use openfnv_data::{AlphaLayer, BaseLayer, Landscape, Quadrant};

use resolve::OwnerQuadrants;

/// One raw quadrant selected from a landscape record.
#[derive(Debug, Clone, Default)]
pub(crate) struct QuadrantSource {
    /// Base layer texture for the quadrant.
    pub(crate) base: Option<FormId>,

    /// Alpha layers and sparse weights in decode order.
    pub(crate) alphas: Vec<AlphaLayer>,
}

impl QuadrantSource {
    /// Captures one quadrant's base texture and alpha layers.
    #[must_use]
    pub(crate) fn from_landscape(landscape: &Landscape, quadrant: Quadrant) -> Self {
        let base = landscape
            .base_layers
            .iter()
            .rev()
            .find(|layer| layer.quadrant == quadrant)
            .map(|layer| layer.texture);
        let alphas = landscape
            .alpha_layers
            .iter()
            .filter(|layer| layer.quadrant == quadrant)
            .cloned()
            .collect();

        Self { base, alphas }
    }

    /// Iterates the texture form IDs referenced by this quadrant.
    pub(crate) fn textures(&self) -> impl Iterator<Item = FormId> + '_ {
        self.base
            .into_iter()
            .chain(self.alphas.iter().map(|layer| layer.texture))
    }
}

/// Raw neighbour quadrants needed to reconcile shared cell and quadrant edges.
#[derive(Debug, Clone, Default)]
pub(crate) struct TerrainBoundarySnapshot {
    /// West cell's south-east quadrant.
    pub(crate) west_lower: Option<QuadrantSource>,

    /// West cell's north-east quadrant.
    pub(crate) west_upper: Option<QuadrantSource>,

    /// South cell's north-west quadrant.
    pub(crate) south_left: Option<QuadrantSource>,

    /// South cell's north-east quadrant.
    pub(crate) south_right: Option<QuadrantSource>,

    /// South-west cell's north-east quadrant.
    pub(crate) southwest: Option<QuadrantSource>,
}

impl TerrainBoundarySnapshot {
    /// Iterates the neighbour quadrants captured by this snapshot.
    pub(crate) fn sources(&self) -> impl Iterator<Item = &QuadrantSource> {
        [
            self.west_lower.as_ref(),
            self.west_upper.as_ref(),
            self.south_left.as_ref(),
            self.south_right.as_ref(),
            self.southwest.as_ref(),
        ]
        .into_iter()
        .flatten()
    }

    /// Hashes the boundary and own layer inputs for scene chunk cache identity.
    #[must_use]
    pub(crate) fn digest(&self, landscape: &Landscape, grid_x: i32, grid_y: i32) -> u64 {
        let mut hasher = DefaultHasher::new();

        grid_x.hash(&mut hasher);
        grid_y.hash(&mut hasher);
        hash_landscape_layers(&mut hasher, landscape);
        hash_quadrant_source(&mut hasher, self.west_lower.as_ref());
        hash_quadrant_source(&mut hasher, self.west_upper.as_ref());
        hash_quadrant_source(&mut hasher, self.south_left.as_ref());
        hash_quadrant_source(&mut hasher, self.south_right.as_ref());
        hash_quadrant_source(&mut hasher, self.southwest.as_ref());

        hasher.finish()
    }
}

/// One resolved blend stack for a terrain quadrant.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TerrainLayerStack {
    /// Texture form IDs in palette order.
    pub(crate) layers: Vec<FormId>,

    /// Row-major per-vertex weights, one row per quadrant sample.
    pub(crate) weights: Vec<f32>,
}

impl TerrainLayerStack {
    /// Resolves the blended layer palette and weights for all four quadrants of a cell.
    #[must_use]
    pub(crate) fn resolve_cell(
        landscape: &Landscape,
        grid_x: i32,
        grid_y: i32,
        layer_paths: &BTreeMap<FormId, String>,
        boundary: Option<&TerrainBoundarySnapshot>,
    ) -> Vec<Self> {
        let own = Quadrant::ALL
            .map(|quadrant| QuadrantSource::from_landscape(landscape, quadrant).merge(layer_paths));
        let owners = OwnerQuadrants::new(boundary, layer_paths);

        Quadrant::ALL
            .into_iter()
            .map(|quadrant| {
                Self::from_quadrant(
                    quadrant,
                    grid_x,
                    grid_y,
                    &own[quadrant.index() as usize],
                    &own,
                    &owners,
                )
            })
            .collect()
    }
}

/// Hashes landscape base and alpha layers for a cache key.
fn hash_landscape_layers(hasher: &mut impl Hasher, landscape: &Landscape) {
    landscape.base_layers.len().hash(hasher);

    for layer in &landscape.base_layers {
        hash_base_layer(hasher, layer);
    }

    landscape.alpha_layers.len().hash(hasher);

    for layer in &landscape.alpha_layers {
        hash_alpha_layer(hasher, layer);
    }
}

/// Hashes one optional boundary quadrant source.
fn hash_quadrant_source(hasher: &mut impl Hasher, source: Option<&QuadrantSource>) {
    match source {
        Some(source) => {
            true.hash(hasher);
            source.base.map(FormId::raw).hash(hasher);
            source.alphas.len().hash(hasher);

            for layer in &source.alphas {
                hash_alpha_layer(hasher, layer);
            }
        }
        None => false.hash(hasher),
    }
}

/// Hashes one base layer.
fn hash_base_layer(hasher: &mut impl Hasher, layer: &BaseLayer) {
    layer.texture.raw().hash(hasher);
    layer.quadrant.index().hash(hasher);
}

/// Hashes one alpha layer and its sparse weights.
fn hash_alpha_layer(hasher: &mut impl Hasher, layer: &AlphaLayer) {
    layer.texture.raw().hash(hasher);
    layer.quadrant.index().hash(hasher);
    layer.layer.hash(hasher);
    layer.weights.len().hash(hasher);

    for weight in &layer.weights {
        weight.vertex.hash(hasher);
        weight.opacity.to_bits().hash(hasher);
    }
}
