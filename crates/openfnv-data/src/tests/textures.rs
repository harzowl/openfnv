//! Landscape texture decoding tests.

use openfnv_formats_esm::{ObjectId, Plugin};

use super::field;
use crate::{LandTexture, TextureSet};

#[test]
fn decodes_a_landscape_texture() {
    let texture = LandTexture::decode([
        field(b"EDID", b"LAsphaltWasteland01\0"),
        field(b"TNAM", &0x0001_f957u32.to_le_bytes()),
        field(b"HNAM", &[2, 30, 30]),
    ])
    .expect("ltex");

    assert_eq!(texture.editor_id.as_deref(), Some("LAsphaltWasteland01"));
    assert_eq!(texture.texture_set.map(|id| id.raw()), Some(0x0001_f957));
}

#[test]
fn decodes_a_texture_set() {
    let set = TextureSet::decode([
        field(b"EDID", b"LandscapeAsphaltWasteland01\0"),
        field(b"TX00", b"Landscape\\AsphaltWasteland01.dds\0"),
        field(b"TX01", b"Landscape\\AsphaltWasteland01_N.dds\0"),
        field(b"TX07", b"Landscape\\AsphaltWasteland01_S.dds\0"),
    ])
    .expect("txst");

    assert_eq!(
        set.editor_id.as_deref(),
        Some("LandscapeAsphaltWasteland01")
    );
    assert_eq!(
        set.diffuse.as_deref(),
        Some("Landscape\\AsphaltWasteland01.dds")
    );
    assert_eq!(
        set.normal.as_deref(),
        Some("Landscape\\AsphaltWasteland01_N.dds")
    );
}

fn retail_record(plugin: &Plugin, object_id: ObjectId) -> openfnv_formats_esm::RecordInfo {
    *plugin
        .records()
        .iter()
        .find(|record| record.form_id.object_id() == object_id)
        .expect("record")
}

#[test]
fn decodes_retail_landscape_textures_when_available() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let plugin = Plugin::open(path).expect("open FalloutNV.esm");
    let ltex = retail_record(&plugin, ObjectId::from_raw(0x0003_8a28));
    let fields = plugin.subrecords(&ltex).expect("ltex fields");
    let texture = LandTexture::decode(fields.iter().map(|field| (field.signature(), field.data())))
        .expect("ltex");

    assert_eq!(texture.texture_set.map(|id| id.raw()), Some(0x0003_8a27));

    let txst = retail_record(&plugin, ObjectId::from_raw(0x0003_8a27));
    let fields = plugin.subrecords(&txst).expect("txst fields");
    let set = TextureSet::decode(fields.iter().map(|field| (field.signature(), field.data())))
        .expect("txst");

    assert_eq!(
        set.diffuse.as_deref(),
        Some("Landscape\\RockCanyonRubbleDirt01.dds")
    );
    assert_eq!(
        set.normal.as_deref(),
        Some("Landscape\\RockCanyonRubbleDirt01_N.dds")
    );
}
