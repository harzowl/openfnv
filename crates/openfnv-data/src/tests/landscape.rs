//! Landscape decoding tests.

use openfnv_formats_esm::{ObjectId, Plugin};

use super::{field, sig};
use crate::{CellGrid, DataError, HeightGrid, Landscape, Quadrant};
use openfnv_core::{ByteRgba, Direction, GameUnits, Position};

fn height_payload(base: f32, deltas: &[i8; 1089]) -> Vec<u8> {
    let mut data = Vec::with_capacity(1096);
    data.extend_from_slice(&base.to_le_bytes());

    for delta in deltas {
        data.push(*delta as u8);
    }

    data.extend_from_slice(&[0, 0, 0]);

    data
}

fn normal_payload() -> Vec<u8> {
    let mut data = vec![0u8; 3267];

    data[..3].copy_from_slice(&[127, 0, 0]);
    data[3..6].copy_from_slice(&[0, 0, 0]);

    data
}

fn color_payload() -> Vec<u8> {
    let mut data = vec![0u8; 3267];

    data[..3].copy_from_slice(&[1, 2, 3]);

    data
}

fn alpha_payload(form: u32, quadrant: u8, layer: [u8; 2]) -> Vec<u8> {
    let mut data = form.to_le_bytes().to_vec();

    data.extend_from_slice(&[quadrant, 9, layer[0], layer[1]]);

    data
}

#[test]
fn reconstructs_heights_with_row_resets_and_scale() {
    let mut deltas = [0i8; 1089];
    deltas[0] = 1;
    deltas[1] = 5;
    deltas[32] = 5;
    deltas[33] = 1;

    let payload = height_payload(10.5, &deltas);
    let heights = HeightGrid::decode(&payload).expect("heights");

    assert_eq!(heights.height(0, 0), Some(88.0));
    assert_eq!(heights.height(1, 0), Some(128.0));
    assert_eq!(heights.height(32, 0), Some(168.0));
    assert_eq!(heights.height(0, 1), Some(96.0));
    assert_eq!(heights.height(33, 0), None);
    assert_eq!(heights.samples().len(), 1089);
}

#[test]
fn decodes_normals_and_colours() {
    let landscape = Landscape::decode([
        field(b"VNML", &normal_payload()),
        field(b"VCLR", &color_payload()),
    ])
    .expect("landscape");

    let normals = landscape.normals.expect("normals");
    let colors = landscape.colors.expect("colours");

    assert_eq!(normals.normal(0, 0), Some(Direction::new(1.0, 0.0, 0.0)));
    assert_eq!(normals.normal(1, 0), Some(Direction::new(0.0, 0.0, 1.0)));
    assert_eq!(colors.color(0, 0), Some(ByteRgba::new(1, 2, 3, 0xff)));
}

#[test]
fn decodes_base_and_alpha_layers() {
    let alpha = alpha_payload(0x5678, 3, [4, 0]);

    let mut weights = Vec::new();
    weights.extend_from_slice(&0u16.to_le_bytes());
    weights.extend_from_slice(&0u16.to_le_bytes());
    weights.extend_from_slice(&0.5f32.to_le_bytes());
    weights.extend_from_slice(&288u16.to_le_bytes());
    weights.extend_from_slice(&0u16.to_le_bytes());
    weights.extend_from_slice(&1.0f32.to_le_bytes());

    let mut base = Vec::new();
    base.extend_from_slice(&0x1234u32.to_le_bytes());
    base.extend_from_slice(&[2, 8, 0xff, 0xff]);

    let landscape = Landscape::decode([
        field(b"DATA", &7u32.to_le_bytes()),
        field(b"BTXT", &base),
        field(b"ATXT", &alpha),
        field(b"VTXT", &weights),
    ])
    .expect("landscape");

    assert!(landscape.flags.has_heights());
    assert!(landscape.flags.has_textures());
    assert_eq!(landscape.base_layers.len(), 1);
    assert_eq!(landscape.base_layers[0].texture.raw(), 0x1234);
    assert_eq!(landscape.base_layers[0].quadrant, Quadrant::TopLeft);
    assert_eq!(landscape.alpha_layers.len(), 1);
    assert_eq!(landscape.alpha_layers[0].layer, 4);
    assert_eq!(landscape.alpha_layers[0].quadrant, Quadrant::TopRight);
    assert_eq!(landscape.alpha_layers[0].weights.len(), 2);
    assert_eq!(landscape.alpha_layers[0].weights[1].vertex, 288);
    assert_eq!(landscape.alpha_layers[0].weights[1].opacity, 1.0);
}

#[test]
fn clamps_alpha_layers_above_the_engine_limit() {
    let alpha = alpha_payload(0, 0, [9, 0]);
    let landscape = Landscape::decode([field(b"ATXT", &alpha)]).expect("landscape");

    assert_eq!(landscape.alpha_layers[0].layer, 5);

    let high = alpha_payload(0, 0, [0xff, 0xff]);

    let landscape = Landscape::decode([field(b"ATXT", &high)]).expect("landscape");

    assert_eq!(landscape.alpha_layers[0].layer, 5);
}

#[test]
fn converts_percent_encoded_vertex_weights_on_load() {
    let alpha = alpha_payload(0, 0, [0, 0]);
    let mut weights = Vec::new();

    for (vertex, opacity) in [(0u16, 1.0f32), (1, 50.0), (2, 0.25)] {
        weights.extend_from_slice(&vertex.to_le_bytes());
        weights.extend_from_slice(&0u16.to_le_bytes());
        weights.extend_from_slice(&opacity.to_le_bytes());
    }

    let landscape =
        Landscape::decode([field(b"ATXT", &alpha), field(b"VTXT", &weights)]).expect("landscape");
    let weights = &landscape.alpha_layers[0].weights;

    assert_eq!(weights[0].opacity, 1.0);
    assert!((weights[1].opacity - 0.5).abs() < f32::EPSILON);
    assert!((weights[2].opacity - 0.25).abs() < f32::EPSILON);
}

#[test]
fn rejects_invalid_quadrants_and_weights() {
    let mut base = Vec::new();
    base.extend_from_slice(&0u32.to_le_bytes());
    base.extend_from_slice(&[4, 8, 0, 0]);

    let error = Landscape::decode([field(b"BTXT", &base)]).expect_err("quadrant");

    assert!(matches!(error, DataError::InvalidQuadrant { quadrant: 4 }));

    let alpha = alpha_payload(0, 0, [0, 0]);
    let mut weights = Vec::new();

    weights.extend_from_slice(&289u16.to_le_bytes());
    weights.extend_from_slice(&0u16.to_le_bytes());
    weights.extend_from_slice(&1.0f32.to_le_bytes());

    let error =
        Landscape::decode([field(b"ATXT", &alpha), field(b"VTXT", &weights)]).expect_err("weight");

    assert!(matches!(error, DataError::InvalidWeight { vertex: 289 }));
}

#[test]
fn rejects_a_short_height_field() {
    let error = HeightGrid::decode(&[0u8; 100]).expect_err("size");

    assert!(matches!(
        error,
        DataError::WrongSize {
            signature,
            expected: 1096,
            ..
        } if signature == sig(b"VHGT")
    ));
}

fn retail_landscape() -> Option<Landscape> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let plugin = Plugin::open(path).expect("open FalloutNV.esm");
    let record = plugin
        .records()
        .iter()
        .find(|record| {
            record.signature == sig(b"LAND")
                && record.form_id.object_id() == ObjectId::from_raw(0x000d_b00e)
        })
        .expect("Goodsprings landscape");
    let subrecords = plugin.subrecords(record).expect("subrecords");

    Some(
        Landscape::decode(
            subrecords
                .iter()
                .map(|item| (item.signature(), item.data())),
        )
        .expect("landscape"),
    )
}

#[test]
fn decodes_goodsprings_landscape_when_available() {
    let Some(landscape) = retail_landscape() else {
        return;
    };
    let heights = landscape.heights.as_ref().expect("heights");
    let minimum = heights.samples().iter().copied().fold(f32::MAX, f32::min);
    let maximum = heights.samples().iter().copied().fold(f32::MIN, f32::max);
    let colors = landscape.colors.as_ref().expect("colours");

    assert_eq!(landscape.flags.raw(), 31);
    assert_eq!(landscape.base_layers.len(), 4);
    assert_eq!(landscape.alpha_layers.len(), 23);
    assert_eq!(landscape.base_layers[0].texture.raw(), 0x0003_8a28);
    assert_eq!(landscape.base_layers[0].quadrant, Quadrant::BottomLeft);
    assert_eq!(landscape.alpha_layers[0].layer, 0);
    assert_eq!(landscape.alpha_layers[0].weights.len(), 90);
    assert_eq!(heights.height(0, 0), Some(8344.0));
    assert!((minimum - 8112.0).abs() < 0.5, "{minimum}");
    assert!((maximum - 8776.0).abs() < 0.5, "{maximum}");
    assert_eq!(colors.color(0, 0), Some(ByteRgba::new(198, 184, 175, 0xff)));
}

#[test]
fn samples_heights_bilinearly() {
    let mut deltas = [0i8; 1089];
    deltas[1] = 1;

    let payload = height_payload(0.0, &deltas);
    let heights = HeightGrid::decode(&payload).expect("heights");

    assert_eq!(
        heights.sample(GameUnits::new(0.0), GameUnits::new(0.0)),
        Some(0.0)
    );
    assert_eq!(
        heights.sample(GameUnits::new(64.0), GameUnits::new(0.0)),
        Some(4.0)
    );
    assert_eq!(
        heights.sample(GameUnits::new(128.0), GameUnits::new(0.0)),
        Some(8.0)
    );
    assert_eq!(
        heights.sample(GameUnits::new(64.0), GameUnits::new(64.0)),
        Some(2.0)
    );
    assert_eq!(
        heights.sample(GameUnits::new(4096.0), GameUnits::new(4096.0)),
        Some(0.0)
    );
}

#[test]
fn rejects_samples_outside_the_cell() {
    let payload = height_payload(0.0, &[0i8; 1089]);
    let heights = HeightGrid::decode(&payload).expect("heights");

    assert_eq!(
        heights.sample(GameUnits::new(-1.0), GameUnits::new(0.0)),
        None
    );
    assert_eq!(
        heights.sample(GameUnits::new(0.0), GameUnits::new(4097.0)),
        None
    );
    assert_eq!(
        heights.sample(GameUnits::new(f32::NAN), GameUnits::new(0.0)),
        None
    );
}

#[test]
fn exposes_owned_layout_queries() {
    assert_eq!(HeightGrid::side(), 33);
    assert_eq!(HeightGrid::sample_count(), 1089);
    assert_eq!(HeightGrid::sample_spacing(), GameUnits::new(128.0));
    assert_eq!(Quadrant::sample_side(), 17);
    assert_eq!(Quadrant::sample_count(), 289);
    assert_eq!(CellGrid::world_size(), GameUnits::new(4096.0));
    assert_eq!(
        CellGrid::containing(Position::new(-1.0, -0.1, 0.0)),
        CellGrid { x: -1, y: -1 }
    );
    assert_eq!(
        CellGrid::containing(Position::new(4096.0, 8191.0, 0.0)),
        CellGrid { x: 1, y: 1 }
    );
}
