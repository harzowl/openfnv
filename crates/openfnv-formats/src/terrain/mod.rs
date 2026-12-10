//! Exterior terrain decoded from `LAND` records.
//!
//! A cell's landscape is a 33x33 sample grid. This module reconstructs the
//! heights, decodes the optional normal and colour layers, groups the texture
//! layers by quadrant, and produces cell-local vertices at 128-unit spacing.
//!
//! The last row and column sit at 4096 units, so they are shared with the
//! neighbouring cell rather than duplicated geometry inside this one.

mod decode;
mod error;
mod grid;
mod lod;
mod quadrant;

pub use error::{Result, TerrainError};
pub use grid::{
    CELL_HALF_SIZE, CELL_SIZE, ColorGrid, GRID_SIDE, GridPoint, HeightGrid, NormalGrid,
    SAMPLE_COUNT, SAMPLE_SPACING, TerrainColor, UP_NORMAL, VCLR_LENGTH, VHGT_LENGTH, VNML_LENGTH,
};
pub use lod::DlodSettings;
pub use quadrant::{
    QUADRANT_COUNT, QUADRANT_SAMPLE_COUNT, QUADRANT_SAMPLE_SIDE, QUADRANT_STRIDE, Quadrant,
};

use crate::FormId;
use crate::esm::{Landscape, LandscapeData, LandscapeLayer, Plugin, Record, Signature, Vector3};

/// One exterior cell's decoded terrain.
#[derive(Debug, Clone, PartialEq)]
pub struct Terrain {
    /// The `DATA` presence flags from the source record.
    pub data: LandscapeData,

    /// The reconstructed heights, when the height flag is set and `VHGT` exists.
    pub heights: Option<HeightGrid>,

    /// The decoded normals, when `VNML` exists.
    pub normals: Option<NormalGrid>,

    /// The decoded colours, when the colour flag is set and `VCLR` exists.
    pub colors: Option<ColorGrid>,

    /// The base and alpha layers for each quadrant, in quadrant order.
    pub quadrants: [TerrainQuadrant; QUADRANT_COUNT],
}

impl Terrain {
    /// Decodes a typed `LAND` record.
    ///
    /// Chunks are gated by their `DATA` bit. A missing chunk leaves that layer
    /// absent rather than failing the cell.
    pub fn from_landscape(landscape: &Landscape) -> Result<Self> {
        decode::decode(landscape)
    }

    /// Builds the flat patch used when a cell has no height data.
    ///
    /// The original draws such a cell at the worldspace's default land height
    /// instead of leaving a hole. The patch has no texture layers, so the
    /// converter falls back to the default landscape texture.
    #[must_use]
    pub fn flat(height: f32) -> Self {
        Self {
            data: LandscapeData::default(),
            heights: Some(HeightGrid::flat(height)),
            normals: None,
            colors: None,
            quadrants: Quadrant::ALL.map(|quadrant| TerrainQuadrant {
                quadrant,
                base_texture: None,
                alpha_layers: Vec::new(),
            }),
        }
    }

    /// Looks up and decodes a `LAND` record through the plugin reader.
    ///
    /// Returns `None` when the FormID is absent, and an error when it names a
    /// record that is not a `LAND`.
    pub fn from_plugin(plugin: &Plugin, form_id: FormId) -> Result<Option<Self>> {
        if let Some(info) = plugin.record_info(form_id)
            && info.signature != Signature::LAND
        {
            return Err(TerrainError::NotLandscape {
                form_id,
                signature: info.signature,
            });
        }

        let Some(record) = plugin.record(form_id)? else {
            return Ok(None);
        };
        let Record::Landscape { landscape } = record else {
            return Ok(None);
        };

        Self::from_landscape(&landscape).map(Some)
    }

    /// Returns the height at a grid point, or `None` when there is no height data.
    #[must_use]
    pub fn height_at(&self, point: GridPoint) -> Option<f32> {
        self.heights.as_ref()?.height(point)
    }

    /// Returns the stored normal at a grid point, falling back to straight up.
    #[must_use]
    pub fn normal_at(&self, point: GridPoint) -> Vector3 {
        self.normals
            .as_ref()
            .and_then(|grid| grid.normal(point))
            .unwrap_or(UP_NORMAL)
    }

    /// Returns the stored colour at a grid point, falling back to white.
    #[must_use]
    pub fn color_at(&self, point: GridPoint) -> TerrainColor {
        self.colors
            .as_ref()
            .and_then(|grid| grid.color(point))
            .unwrap_or(TerrainColor::WHITE)
    }

    /// Returns a sample's cell-local position.
    ///
    /// X increases east and Y increases north from the cell's south-west
    /// corner. The last row and column land on 4096 and are shared with the
    /// neighbouring cell.
    #[must_use]
    pub fn vertex_position(&self, point: GridPoint) -> Option<Vector3> {
        Some(Vector3 {
            x: point.column as f32 * SAMPLE_SPACING,
            y: point.row as f32 * SAMPLE_SPACING,
            z: self.height_at(point)?,
        })
    }

    /// Builds all 1089 lit vertices in row-major order.
    ///
    /// Returns an empty vector when the record has no height data.
    #[must_use]
    pub fn vertices(&self) -> Vec<TerrainVertex> {
        let Some(heights) = &self.heights else {
            return Vec::new();
        };

        let mut vertices = Vec::with_capacity(SAMPLE_COUNT);

        for (row, row_heights) in heights.samples().chunks_exact(GRID_SIDE).enumerate() {
            for (column, height) in row_heights.iter().enumerate() {
                let point = GridPoint::new(row, column);
                vertices.push(TerrainVertex {
                    position: Vector3 {
                        x: column as f32 * SAMPLE_SPACING,
                        y: row as f32 * SAMPLE_SPACING,
                        z: *height,
                    },
                    normal: self.normal_at(point),
                    color: self.color_at(point),
                });
            }
        }

        vertices
    }
}

/// One cell-local terrain vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainVertex {
    /// Cell-local position; the entity is placed at the cell origin.
    pub position: Vector3,

    /// The unit normal, straight up when the record has none.
    pub normal: Vector3,

    /// The vertex colour, white when the record has none.
    pub color: TerrainColor,
}

/// One quadrant's texture layers.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainQuadrant {
    /// Which quarter of the cell this patch covers.
    pub quadrant: Quadrant,

    /// The `BTXT` base texture, when present.
    pub base_texture: Option<LandscapeLayer>,

    /// The `ATXT` additional layers in file order.
    pub alpha_layers: Vec<TerrainAlphaLayer>,
}

/// One additional landscape texture layer and its sparse weights.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainAlphaLayer {
    /// The `ATXT` header.
    pub texture: LandscapeLayer,

    /// The decoded `VTXT` entries. Missing vertices have zero weight.
    pub weights: Vec<VertexWeight>,
}

/// One sparse alpha weight inside a quadrant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VertexWeight {
    /// Position in the quadrant's 17x17 grid.
    pub position: u16,

    /// The layer weight, normally 0..1.
    pub weight: f32,
}
