//! A synthetic north-rising terrain fixture for the physics tests.

use openfnv_formats::FormId;
use openfnv_formats::esm::{Landscape, LandscapeData, RecordFlags};
use openfnv_formats::terrain::Terrain;

/// The number of samples along one edge of the height grid.
const GRID_SIDE: usize = 33;

/// The number of samples in the height grid.
const SAMPLE_COUNT: usize = GRID_SIDE * GRID_SIDE;

/// The unused trailing bytes in `VHGT`.
const PADDING_BYTES: usize = 3;

/// The base height of the ramp.
const BASE_HEIGHT: f32 = 0.0;

/// The height step added at the start of each row.
const ROW_STEP: u8 = 1;

/// The first row that has a previous row to accumulate from.
const FIRST_ROW: usize = 1;

/// The `DATA` flag for a cell with heights.
const HEIGHT_FLAG: u32 = 0x1;

/// Builds a cell that rises one height step per row to the north.
pub fn ramp_terrain() -> Terrain {
    let mut deltas = vec![0u8; SAMPLE_COUNT];

    for row in FIRST_ROW..GRID_SIDE {
        deltas[row * GRID_SIDE] = ROW_STEP;
    }

    let mut heights = Vec::with_capacity(4 + SAMPLE_COUNT + PADDING_BYTES);
    heights.extend_from_slice(&BASE_HEIGHT.to_le_bytes());
    heights.extend_from_slice(&deltas);
    heights.extend(std::iter::repeat_n(0u8, PADDING_BYTES));

    let landscape = Landscape {
        form_id: FormId::from_raw(0),
        flags: RecordFlags::from_raw(0),
        data: LandscapeData::from_raw(HEIGHT_FLAG),
        vertex_heights: Some(heights),
        vertex_normals: None,
        vertex_colors: None,
        base_textures: Vec::new(),
        alpha_layers: Vec::new(),
    };

    Terrain::from_landscape(&landscape).expect("synthetic terrain decodes")
}
