//! Synthetic region record tests.

use openfnv_formats::FormId;
use openfnv_formats::esm::{
    ClimateWeather, GameString, Record, Region, RegionDataType, RegionPayload, RegionPoint,
};

use crate::support as builder;
use crate::support::{lookup, plugin_with};

/// Builds one polygon subrecord pair.
fn shape(falloff: u32, points: &[f32]) -> Vec<u8> {
    [
        builder::sub(*b"RPLI", &falloff.to_le_bytes()),
        builder::sub(*b"RPLD", &builder::floats(points)),
    ]
    .concat()
}

/// Builds one `RDAT` header.
fn region_data(kind: u32, overrides: bool, priority: u8) -> Vec<u8> {
    let mut data = kind.to_le_bytes().to_vec();
    data.push(u8::from(overrides));
    data.push(priority);
    data.extend_from_slice(&0u16.to_le_bytes());

    builder::sub(*b"RDAT", &data)
}

/// Builds a synthetic plugin around one region record and parses it.
fn region_from(data: &[u8]) -> Region {
    let record = builder::record(*b"REGN", 0, 0, data);
    let plugin = plugin_with(&record);
    let Record::Region { region } = lookup(&plugin, 0) else {
        panic!("expected a REGN record");
    };

    region
}

#[test]
fn parses_shapes_and_region_weather() {
    let worldspace: u32 = 0x000D_A726;
    let weather: u32 = 0x0012_37D7;
    let mut weather_entry = weather.to_le_bytes().to_vec();
    weather_entry.extend_from_slice(&100u32.to_le_bytes());
    weather_entry.extend_from_slice(&0u32.to_le_bytes());

    let data = [
        builder::sub(*b"EDID", b"TestRegion\0"),
        builder::sub(*b"WNAM", &worldspace.to_le_bytes()),
        builder::sub(*b"RCLR", &[255, 128, 128, 0]),
        shape(1024, &[0.0, 0.0, 100.0, 0.0, 100.0, 100.0, 0.0, 100.0]),
        shape(512, &[200.0, 0.0, 300.0, 0.0, 300.0, 100.0, 200.0, 100.0]),
        region_data(3, false, 100),
        builder::sub(*b"RDWT", &weather_entry),
    ]
    .concat();
    let region = region_from(&data);

    assert_eq!(
        region.editor_id.as_ref().map(|id| id.as_str()),
        Some("TestRegion")
    );
    assert_eq!(region.worldspace, Some(FormId::from_raw(worldspace)));
    assert_eq!(region.shapes.len(), 2);
    assert_eq!(region.shapes[0].edge_falloff, 1024);
    assert_eq!(region.shapes[1].edge_falloff, 512);
    assert!(region.contains(RegionPoint { x: 50.0, y: 50.0 }));
    assert!(!region.contains(RegionPoint { x: 150.0, y: 50.0 }));
    assert_eq!(
        region.weather(),
        Some(
            [ClimateWeather {
                weather: FormId::from_raw(weather),
                chance: 100,
                global: None,
            }]
            .as_slice()
        )
    );
}

#[test]
fn parses_map_and_landscape_data() {
    let data = [
        builder::sub(*b"EDID", b"MapRegion\0"),
        shape(64, &[10.0, 10.0, 210.0, 10.0, 210.0, 210.0, 10.0, 210.0]),
        region_data(4, true, 70),
        builder::sub(*b"RDMP", b"Goodsprings\0"),
        region_data(5, false, 50),
        builder::sub(*b"ICON", b"Trees\\CanopyShadow.dds\0"),
    ]
    .concat();
    let region = region_from(&data);

    assert_eq!(region.data.len(), 2);
    assert_eq!(region.data[0].kind, RegionDataType::Map);
    assert_eq!(
        region.data[0].payload,
        RegionPayload::Map {
            name: Some(GameString::from_bytes(b"Goodsprings")),
        }
    );
    assert_eq!(region.data[1].kind, RegionDataType::Landscape);
    assert_eq!(
        region.data[1].payload,
        RegionPayload::Landscape {
            texture: Some(GameString::from_bytes(b"Trees\\CanopyShadow.dds")),
        }
    );
}

#[test]
fn ignores_shapes_with_fewer_than_three_points() {
    let data = [
        builder::sub(*b"EDID", b"Broken\0"),
        shape(0, &[0.0, 0.0, 100.0, 0.0]),
        builder::sub(*b"RDAT", &[3, 0, 1, 0, 0, 0, 0, 0]),
    ]
    .concat();
    let region = region_from(&data);

    assert!(region.shapes.is_empty());
}
