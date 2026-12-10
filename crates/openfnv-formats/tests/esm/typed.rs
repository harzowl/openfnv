use openfnv_formats::FormId;
use openfnv_formats::esm::{CellGrid, Plugin, Record, StaticCollection};

use crate::support as builder;

#[test]
fn parses_cell_grid_data() {
    let plane = [
        (-18i32).to_le_bytes(),
        0i32.to_le_bytes(),
        1u32.to_le_bytes(),
    ]
    .concat();
    let data = builder::sub(*b"DATA", &[0]);
    let xclc = builder::sub(*b"XCLC", &plane);
    let cell = builder::record(*b"CELL", 0, 0x0010_0000, &[data, xclc].concat());
    let plugin = plugin_with(&cell);

    let Record::Cell { cell } = lookup(&plugin, 0x0010_0000) else {
        panic!("expected a CELL record");
    };

    assert_eq!(cell.is_interior(), Some(false));
    assert_eq!(
        cell.grid,
        Some(CellGrid {
            x: -18,
            y: 0,
            hidden_quadrants: 1
        })
    );
}

#[test]
fn parses_a_reference() {
    let base: u32 = 0x0000_0100;
    let parent: u32 = 0x0000_0200;
    let door: u32 = 0x0000_0300;
    let placement = builder::floats(&[1.0, 2.0, 3.0, 0.1, 0.2, 0.3]);
    let enable_parent = [parent.to_le_bytes(), [4u8, 0, 0, 0]].concat();
    let teleport = [
        door.to_le_bytes().to_vec(),
        builder::floats(&[4.0, 5.0, 6.0, 0.4, 0.5, 0.6]),
        1u32.to_le_bytes().to_vec(),
    ]
    .concat();
    let data = [
        builder::sub(*b"NAME", &base.to_le_bytes()),
        builder::sub(*b"DATA", &placement),
        builder::sub(*b"XSCL", &2.5f32.to_le_bytes()),
        builder::sub(*b"XESP", &enable_parent),
        builder::sub(*b"XTEL", &teleport),
    ]
    .concat();
    let reference = builder::record(*b"REFR", 0, 0x0011_0000, &data);
    let plugin = plugin_with(&reference);

    let Record::Reference { reference } = lookup(&plugin, 0x0011_0000) else {
        panic!("expected a REFR record");
    };

    assert_eq!(reference.base, Some(FormId::from_raw(base)));
    assert_eq!(reference.scale, Some(2.5));
    assert_eq!(
        reference.placement.map(|placement| placement.position.x),
        Some(1.0)
    );
    assert_eq!(
        reference.enable_parent.map(|parent| parent.form_id),
        Some(FormId::from_raw(parent))
    );

    let teleport = reference.teleport.expect("XTEL is present");

    assert_eq!(teleport.door, FormId::from_raw(door));
    assert_eq!(teleport.position.x, 4.0);
    assert_eq!(teleport.rotation.z, 0.6);
    assert_eq!(teleport.flags, 1);
}

#[test]
fn parses_landscape_layers() {
    let layer: u32 = 0x0000_0300;
    let mut btxt = layer.to_le_bytes().to_vec();
    btxt.push(2);
    btxt.push(0);
    btxt.extend_from_slice(&0i16.to_le_bytes());

    let data = [
        builder::sub(*b"DATA", &3u32.to_le_bytes()),
        builder::sub(*b"VHGT", &[1, 2, 3]),
        builder::sub(*b"VNML", &[4, 5, 6]),
        builder::sub(*b"BTXT", &btxt),
    ]
    .concat();
    let landscape = builder::record(*b"LAND", 0, 0x0012_0000, &data);
    let plugin = plugin_with(&landscape);

    let Record::Landscape { landscape } = lookup(&plugin, 0x0012_0000) else {
        panic!("expected a LAND record");
    };

    assert!(landscape.data.has_heights());
    assert!(landscape.data.has_colors());
    assert_eq!(
        landscape.vertex_heights.as_deref(),
        Some([1, 2, 3].as_slice())
    );
    assert_eq!(landscape.base_textures.len(), 1);
    assert_eq!(landscape.base_textures[0].texture, FormId::from_raw(layer));
    assert_eq!(landscape.base_textures[0].quadrant, 2);
}

#[test]
fn parses_texture_records() {
    let texture_set: u32 = 0x0000_0400;
    let ltex = builder::record(
        *b"LTEX",
        0,
        0x0013_0000,
        &builder::sub(*b"TNAM", &texture_set.to_le_bytes()),
    );
    let images = [
        builder::sub(*b"TX00", b"textures\\rock.dds\0"),
        builder::sub(*b"TX01", b"textures\\rock_n.dds\0"),
    ]
    .concat();
    let txst = builder::record(*b"TXST", 0, 0x0014_0000, &images);
    let plugin = plugin_with(&[ltex, txst].concat());

    let Record::LandscapeTexture {
        landscape_texture: texture,
    } = lookup(&plugin, 0x0013_0000)
    else {
        panic!("expected an LTEX record");
    };
    let Record::TextureSet {
        texture_set: images,
    } = lookup(&plugin, 0x0014_0000)
    else {
        panic!("expected a TXST record");
    };

    assert_eq!(texture.texture_set, Some(FormId::from_raw(texture_set)));
    assert_eq!(
        images.base_image.as_ref().map(|text| text.as_str()),
        Some("textures\\rock.dds")
    );
    assert_eq!(
        images.normal_map.as_ref().map(|text| text.as_str()),
        Some("textures\\rock_n.dds")
    );
}

/// The base record placed by the synthetic collection.
const COLLECTION_PART: u32 = 0x0000_0500;

#[test]
fn parses_a_static_collection() {
    let collection = static_collection(&[builder::floats(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0])]);

    assert_eq!(collection.parts.len(), 1);
    assert_eq!(
        collection.parts[0].form_id,
        FormId::from_raw(COLLECTION_PART)
    );
    assert_eq!(collection.parts[0].placements.len(), 1);
    assert_eq!(collection.parts[0].placements[0].position.z, 3.0);
    assert_eq!(collection.parts[0].placements[0].scale, 1.0);
}

#[test]
fn parses_every_static_collection_placement() {
    let first = builder::floats(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0]);
    let second = builder::floats(&[4.0, 5.0, 6.0, 0.0, 0.0, 0.0, 2.0]);
    let collection = static_collection(&[first, second]);

    assert_eq!(collection.parts.len(), 1);
    assert_eq!(collection.parts[0].placements.len(), 2);
    assert_eq!(collection.parts[0].placements[0].position.x, 1.0);
    assert_eq!(collection.parts[0].placements[1].position.x, 4.0);
    assert_eq!(collection.parts[0].placements[1].scale, 2.0);
}

/// Parses one synthetic `SCOL` record with the given part placements.
fn static_collection(placements: &[Vec<u8>]) -> StaticCollection {
    let data = [
        builder::sub(*b"ONAM", &COLLECTION_PART.to_le_bytes()),
        builder::sub(*b"DATA", &placements.concat()),
    ]
    .concat();
    let collection = builder::record(*b"SCOL", 0, 0x0015_0000, &data);
    let plugin = plugin_with(&collection);

    let Record::StaticCollection {
        static_collection: collection,
    } = lookup(&plugin, 0x0015_0000)
    else {
        panic!("expected an SCOL record");
    };

    collection
}

/// Opens a plugin with the given top-level records.
fn plugin_with(records: &[u8]) -> Plugin {
    let bytes = builder::header(1.34, 0, &[], records);

    Plugin::open("Base.esm", bytes).expect("synthetic plugin should parse")
}

/// Looks up a record and unwraps it.
fn lookup(plugin: &Plugin, form_id: u32) -> Record {
    plugin
        .record(FormId::from_raw(form_id))
        .expect("record should parse")
        .expect("record should exist")
}
