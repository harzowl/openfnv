use super::*;
use openfnv_formats_esm::Signature;

use crate::tests::list::weather_list;

fn field<'a>(signature: Signature, data: &'a [u8]) -> crate::RecordField<'a> {
    crate::RecordField::new(signature, data)
}

#[test]
fn decodes_a_region_polygon() {
    let mut points = Vec::new();

    for (x, y) in [(0.0f32, 0.0f32), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
        points.extend_from_slice(&x.to_le_bytes());
        points.extend_from_slice(&y.to_le_bytes());
    }

    let region = Region::decode([
        field(
            Signature::new(b'E', b'D', b'I', b'D'),
            b"TestRegion\0".as_slice(),
        ),
        field(
            Signature::new(b'W', b'N', b'A', b'M'),
            0x800u32.to_le_bytes().as_slice(),
        ),
        field(
            Signature::new(b'R', b'P', b'L', b'I'),
            4u32.to_le_bytes().as_slice(),
        ),
        field(Signature::new(b'R', b'P', b'L', b'D'), points.as_slice()),
    ])
    .expect("region");

    assert_eq!(region.editor_id.as_deref(), Some("TestRegion"));
    assert_eq!(region.worldspace, Some(FormId::from_raw(0x800)));
    assert_eq!(region.shapes.len(), 1);
    assert_eq!(region.shapes[0].edge_falloff, 4);
    assert!((region.weight(RegionPoint { x: 5.0, y: 5.0 }) - 1.0).abs() < 1e-3);
    assert_eq!(region.weight(RegionPoint { x: 20.0, y: 5.0 }), 0.0);
}

#[test]
fn decodes_region_weather_data() {
    let mut data_entry = 3u32.to_le_bytes().to_vec();
    data_entry.extend_from_slice(&[0, 100, 0, 0]);

    let mut weather = Vec::new();
    weather.extend_from_slice(&0x800u32.to_le_bytes());
    weather.extend_from_slice(&100u32.to_le_bytes());
    weather.extend_from_slice(&0x801u32.to_le_bytes());

    let region = Region::decode([
        field(
            Signature::new(b'E', b'D', b'I', b'D'),
            b"WeatherRegion\0".as_slice(),
        ),
        field(Signature::new(b'R', b'D', b'A', b'T'), &data_entry),
        field(Signature::new(b'R', b'D', b'W', b'T'), &weather),
    ])
    .expect("region");

    assert_eq!(region.weathers.len(), 1);

    let weather = region.weathers[0];
    assert_eq!(weather.weather, FormId::from_raw(0x800));
    assert_eq!(weather.fallback.chance, 100);
    assert_eq!(weather.global, Some(FormId::from_raw(0x801)));
    assert!(!region.weather_override);
    assert_eq!(region.weather_priority, 100);
}

#[test]
fn decodes_region_imposter_references() {
    let mut imposter_entry = 8u32.to_le_bytes().to_vec();
    imposter_entry.extend_from_slice(&[0, 50, 0, 0]);

    let mut refs = Vec::new();
    refs.extend_from_slice(&0x0015_efc3u32.to_le_bytes());
    refs.extend_from_slice(&0x0016_ade8u32.to_le_bytes());

    let mut weather_entry = 3u32.to_le_bytes().to_vec();
    weather_entry.extend_from_slice(&[0, 100, 0, 0]);

    let region = Region::decode([
        field(
            Signature::new(b'E', b'D', b'I', b'D'),
            b"ImposterRegion\0".as_slice(),
        ),
        field(Signature::new(b'R', b'D', b'A', b'T'), &weather_entry),
        field(Signature::new(b'R', b'D', b'I', b'D'), refs.as_slice()),
        field(Signature::new(b'R', b'D', b'A', b'T'), &imposter_entry),
        field(Signature::new(b'R', b'D', b'I', b'D'), refs.as_slice()),
    ])
    .expect("region");

    assert_eq!(
        region.imposter_refs,
        [FormId::from_raw(0x0015_efc3), FormId::from_raw(0x0016_ade8)]
    );
    assert!(region.weathers.is_empty());
}

#[test]
fn region_weather_list_replaces_and_sorts() {
    let mut data_entry = 3u32.to_le_bytes().to_vec();
    data_entry.extend_from_slice(&[0, 100, 0, 0]);

    let first = weather_list(&[(0x810, 10), (0x811, 80)]);
    let second = weather_list(&[(0x812, 5)]);
    let decode = |lists: &[&[u8]]| {
        let mut fields = vec![field(
            Signature::new(b'R', b'D', b'A', b'T'),
            data_entry.as_slice(),
        )];
        fields.extend(
            lists
                .iter()
                .map(|list| field(Signature::new(b'R', b'D', b'W', b'T'), list)),
        );

        let region = Region::decode(fields).expect("region");

        region
            .weathers
            .iter()
            .map(|entry| entry.weather.raw())
            .collect::<Vec<_>>()
    };

    assert_eq!(decode(&[first.as_slice(), &[], second.as_slice()]), [0x812]);
    assert_eq!(decode(&[first.as_slice()]), [0x811, 0x810]);
}
