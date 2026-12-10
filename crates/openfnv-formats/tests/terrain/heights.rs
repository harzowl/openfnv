use openfnv_formats::esm::Vector3;
use openfnv_formats::terrain::{
    CELL_SIZE, GRID_SIDE, GridPoint, SAMPLE_COUNT, SAMPLE_SPACING, Terrain, UP_NORMAL, VNML_LENGTH,
};

use crate::fixtures;
use crate::support as builder;

/// The `LAND` height flag.
const HEIGHTS: u32 = 0x0000_0001;

#[test]
fn truncates_and_scales_the_base() {
    let terrain = decode(2.5, &[0; SAMPLE_COUNT], None);

    assert_eq!(terrain.height_at(GridPoint::new(0, 0)), Some(16.0));
    assert_eq!(
        terrain.height_at(GridPoint::new(GRID_SIDE - 1, GRID_SIDE - 1)),
        Some(16.0)
    );
}

#[test]
fn applies_the_row_and_column_cumulative_rule() {
    let mut deltas = vec![0i8; SAMPLE_COUNT];
    deltas[0] = 1;
    deltas[1] = 2;
    deltas[GRID_SIDE - 1] = 5;
    deltas[GRID_SIDE] = 1;
    deltas[GRID_SIDE + 1] = -1;

    let terrain = decode(0.0, &deltas, None);

    assert_eq!(terrain.height_at(GridPoint::new(0, 0)), Some(8.0));
    assert_eq!(terrain.height_at(GridPoint::new(0, 1)), Some(24.0));
    assert_eq!(
        terrain.height_at(GridPoint::new(0, GRID_SIDE - 1)),
        Some(64.0)
    );
    assert_eq!(terrain.height_at(GridPoint::new(1, 0)), Some(16.0));
    assert_eq!(terrain.height_at(GridPoint::new(1, 1)), Some(8.0));
}

#[test]
fn truncates_negative_heights_toward_zero() {
    let mut deltas = vec![0i8; SAMPLE_COUNT];
    deltas[0] = -1;

    let terrain = decode(-0.5, &deltas, None);

    assert_eq!(terrain.height_at(GridPoint::new(0, 0)), Some(-8.0));
}

#[test]
fn seam_samples_reach_the_next_cell() {
    let terrain = decode(0.0, &[0; SAMPLE_COUNT], None);
    let first = terrain
        .vertex_position(GridPoint::new(0, 1))
        .expect("height data should produce a vertex");
    let last = terrain
        .vertex_position(GridPoint::new(GRID_SIDE - 1, GRID_SIDE - 1))
        .expect("height data should produce a vertex");
    let vertices = terrain.vertices();

    assert_eq!(first.x, SAMPLE_SPACING);
    assert_eq!(first.y, 0.0);
    assert_eq!(last.x, CELL_SIZE);
    assert_eq!(last.y, CELL_SIZE);
    assert_eq!(vertices.len(), SAMPLE_COUNT);
    assert_eq!(vertices.last().expect("grid is not empty").position, last);
}

#[test]
fn missing_normals_fall_back_to_up() {
    let terrain = decode(0.0, &[0; SAMPLE_COUNT], None);

    assert!(terrain.normals.is_none());
    assert_eq!(terrain.normal_at(GridPoint::new(4, 9)), UP_NORMAL);
}

#[test]
fn decodes_and_normalises_signed_normals() {
    let mut components = vec![0i8; VNML_LENGTH];
    components[0] = 127;
    components[VNML_LENGTH - 1] = -127;

    let terrain = decode_with_normals(&components);

    assert_eq!(
        terrain.normal_at(GridPoint::new(0, 0)),
        Vector3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    );
    assert_eq!(
        terrain.normal_at(GridPoint::new(GRID_SIDE - 1, GRID_SIDE - 1)),
        Vector3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        }
    );
    assert_eq!(terrain.normal_at(GridPoint::new(1, 1)), UP_NORMAL);
}

#[test]
fn flat_patch_fills_every_sample() {
    let terrain = Terrain::flat(-2500.0);

    assert_eq!(terrain.height_at(GridPoint::new(0, 0)), Some(-2500.0));
    assert_eq!(
        terrain.height_at(GridPoint::new(GRID_SIDE - 1, GRID_SIDE - 1)),
        Some(-2500.0)
    );
}

/// Builds a plugin with `VHGT` and optional `VNML`.
fn decode(base: f32, deltas: &[i8], normals: Option<&[i8]>) -> Terrain {
    let mut subrecords = vec![builder::sub(*b"VHGT", &builder::vhgt(base, deltas))];

    if let Some(normals) = normals {
        subrecords.push(builder::sub(*b"VNML", &builder::signed_bytes(normals)));
    }

    let record = fixtures::land(HEIGHTS, &subrecords);

    fixtures::terrain(&fixtures::plugin(&record))
}

/// Builds terrain whose normals are all zero except at the corners.
fn decode_with_normals(components: &[i8]) -> Terrain {
    decode(0.0, &[0; SAMPLE_COUNT], Some(components))
}
