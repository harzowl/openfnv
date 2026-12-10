//! Decoding of one typed `LAND` record into terrain data.

use crate::esm::Landscape;

use super::error::{Result, TerrainError};
use super::grid::{ColorGrid, HeightGrid, NormalGrid};
use super::quadrant::{QUADRANT_COUNT, QUADRANT_SAMPLE_COUNT, Quadrant};
use super::{Terrain, TerrainAlphaLayer, TerrainQuadrant, VertexWeight};

/// The length of one `VTXT` entry.
const WEIGHT_ENTRY_LENGTH: usize = 8;

/// The byte offset of the vertex-position field in a `VTXT` entry.
const WEIGHT_POSITION_OFFSET: usize = 0;

/// The length of the vertex-position field in a `VTXT` entry.
const WEIGHT_POSITION_LENGTH: usize = 2;

/// The length of the unused field in a `VTXT` entry.
const WEIGHT_RESERVED_LENGTH: usize = 2;

/// The byte offset of the weight value in a `VTXT` entry.
const WEIGHT_VALUE_OFFSET: usize = WEIGHT_POSITION_LENGTH + WEIGHT_RESERVED_LENGTH;

/// Some files store weights as percentages instead of fractions.
const PERCENT_WEIGHT_THRESHOLD: f32 = 1.0;

/// The divisor for percentage weights.
const PERCENT_WEIGHT_SCALE: f32 = 100.0;

/// The highest additional texture layer the engine addresses.
const MAX_ALPHA_LAYER: i16 = 5;

/// Decodes a typed `LAND` record into heights, normals, colours, and layers.
pub(super) fn decode(landscape: &Landscape) -> Result<Terrain> {
    let data = landscape.data;
    let heights = decode_heights(landscape)?;
    let normals = decode_normals(landscape)?;
    let colors = decode_colors(landscape)?;
    let quadrants = if data.has_textures() {
        decode_quadrants(landscape)?
    } else {
        empty_quadrants()
    };

    Ok(Terrain {
        data,
        heights,
        normals,
        colors,
        quadrants,
    })
}

/// Decodes `VHGT` when the height flag is set.
fn decode_heights(landscape: &Landscape) -> Result<Option<HeightGrid>> {
    if !landscape.data.has_heights() {
        return Ok(None);
    }

    landscape
        .vertex_heights
        .as_deref()
        .map(HeightGrid::parse)
        .transpose()
}

/// Decodes `VNML` when the height flag is set.
fn decode_normals(landscape: &Landscape) -> Result<Option<NormalGrid>> {
    if !landscape.data.has_heights() {
        return Ok(None);
    }

    landscape
        .vertex_normals
        .as_deref()
        .map(NormalGrid::parse)
        .transpose()
}

/// Decodes `VCLR` when the colour flag is set.
fn decode_colors(landscape: &Landscape) -> Result<Option<ColorGrid>> {
    if !landscape.data.has_colors() {
        return Ok(None);
    }

    landscape
        .vertex_colors
        .as_deref()
        .map(ColorGrid::parse)
        .transpose()
}

/// Builds four empty quadrants.
fn empty_quadrants() -> [TerrainQuadrant; QUADRANT_COUNT] {
    Quadrant::ALL.map(|quadrant| TerrainQuadrant {
        quadrant,
        base_texture: None,
        alpha_layers: Vec::new(),
    })
}

/// Assigns `BTXT` and `ATXT` data to their quadrants.
fn decode_quadrants(landscape: &Landscape) -> Result<[TerrainQuadrant; QUADRANT_COUNT]> {
    let mut quadrants = empty_quadrants();

    for layer in &landscape.base_textures {
        let quadrant = quadrant(layer.quadrant)?;
        quadrants[quadrant.index()].base_texture = Some(*layer);
    }

    for layer in &landscape.alpha_layers {
        let quadrant = quadrant(layer.texture.quadrant)?;
        check_layer(layer.texture.layer)?;

        let weights = decode_weights(layer.vertex_weights.as_deref())?;
        quadrants[quadrant.index()]
            .alpha_layers
            .push(TerrainAlphaLayer {
                texture: layer.texture,
                weights,
            });
    }

    Ok(quadrants)
}

/// Resolves a raw quadrant byte.
fn quadrant(index: u8) -> Result<Quadrant> {
    Quadrant::from_index(index).ok_or(TerrainError::InvalidQuadrant {
        quadrant: index,
        max: Quadrant::MAX_INDEX,
    })
}

/// Rejects an alpha layer outside the engine's fixed array.
fn check_layer(layer: i16) -> Result<()> {
    if (0..=MAX_ALPHA_LAYER).contains(&layer) {
        return Ok(());
    }

    Err(TerrainError::InvalidLayer {
        layer,
        max: MAX_ALPHA_LAYER,
    })
}

/// Decodes sparse `VTXT` entries for one alpha layer.
fn decode_weights(raw: Option<&[u8]>) -> Result<Vec<VertexWeight>> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };

    if raw.len() % WEIGHT_ENTRY_LENGTH != 0 {
        return Err(TerrainError::BadVertexWeightSize {
            actual: raw.len(),
            entry: WEIGHT_ENTRY_LENGTH,
        });
    }

    raw.chunks_exact(WEIGHT_ENTRY_LENGTH)
        .map(decode_weight)
        .collect()
}

/// Decodes one eight-byte `VTXT` entry.
fn decode_weight(entry: &[u8]) -> Result<VertexWeight> {
    let position = u16::from_le_bytes([
        entry[WEIGHT_POSITION_OFFSET],
        entry[WEIGHT_POSITION_OFFSET + 1],
    ]);

    if usize::from(position) >= QUADRANT_SAMPLE_COUNT {
        return Err(TerrainError::InvalidWeightPosition {
            position,
            limit: QUADRANT_SAMPLE_COUNT,
        });
    }

    let value = f32::from_le_bytes([
        entry[WEIGHT_VALUE_OFFSET],
        entry[WEIGHT_VALUE_OFFSET + 1],
        entry[WEIGHT_VALUE_OFFSET + 2],
        entry[WEIGHT_VALUE_OFFSET + 3],
    ]);
    let weight = if value > PERCENT_WEIGHT_THRESHOLD {
        value / PERCENT_WEIGHT_SCALE
    } else {
        value
    };

    Ok(VertexWeight { position, weight })
}
