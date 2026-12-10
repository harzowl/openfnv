use openfnv_formats::terrain::{GridPoint, SAMPLE_COUNT, Terrain, TerrainColor, VCLR_LENGTH};

use crate::fixtures;
use crate::support as builder;

/// The `LAND` height flag.
const HEIGHTS: u32 = 0x0000_0001;

/// The `LAND` colour flag.
const COLORS: u32 = 0x0000_0002;

#[test]
fn scales_color_channels_and_sets_alpha() {
    let mut colors = vec![0u8; VCLR_LENGTH];
    colors[0] = 255;
    colors[1] = 128;
    colors[2] = 0;

    let terrain = decode(COLORS, Some(&colors));

    assert_eq!(
        terrain.color_at(GridPoint::new(0, 0)),
        TerrainColor {
            red: 1.0,
            green: 128.0 / 255.0,
            blue: 0.0,
            alpha: 1.0,
        }
    );
}

#[test]
fn missing_colors_fall_back_to_white() {
    let terrain = decode(0, None);

    assert!(terrain.colors.is_none());
    assert_eq!(terrain.color_at(GridPoint::new(2, 3)), TerrainColor::WHITE);
}

#[test]
fn color_data_is_gated_by_its_flag() {
    let colors = vec![255u8; VCLR_LENGTH];
    let terrain = decode_with_raw_colors(&colors);

    assert!(terrain.colors.is_none());
    assert_eq!(terrain.color_at(GridPoint::new(0, 0)), TerrainColor::WHITE);
}

/// Decodes terrain with height data and optional colours.
fn decode(color_flag: u32, colors: Option<&[u8]>) -> Terrain {
    let heights = builder::sub(*b"VHGT", &builder::vhgt(0.0, &[0; SAMPLE_COUNT]));
    let mut subrecords = vec![heights];

    if let Some(colors) = colors {
        subrecords.push(builder::sub(*b"VCLR", colors));
    }

    let record = fixtures::land(HEIGHTS | color_flag, &subrecords);

    fixtures::terrain(&fixtures::plugin(&record))
}

/// Decodes terrain that contains `VCLR` without the colour flag.
fn decode_with_raw_colors(colors: &[u8]) -> Terrain {
    let heights = builder::sub(*b"VHGT", &builder::vhgt(0.0, &[0; SAMPLE_COUNT]));
    let record = fixtures::land(HEIGHTS, &[heights, builder::sub(*b"VCLR", colors)]);

    fixtures::terrain(&fixtures::plugin(&record))
}
