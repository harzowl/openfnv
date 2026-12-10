use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Cell, CellGrid, ObjectBounds, Plugin, Record, StaticCollection, Vector3, WaterColor,
};

use crate::support as builder;

/// Builds one exterior cell whose `XCLC` payload is `grid`.
fn cell_with_grid(grid: &[u8], form_id: u32) -> Cell {
    let data = builder::sub(*b"DATA", &[0]);
    let xclc = builder::sub(*b"XCLC", grid);
    let record = builder::record(*b"CELL", 0, form_id, &[data, xclc].concat());
    let plugin = plugin_with(&record);

    let Record::Cell { cell } = lookup(&plugin, form_id) else {
        panic!("expected a CELL record");
    };

    cell
}

#[test]
fn parses_cell_grid_data() {
    let plane = [
        (-18i32).to_le_bytes(),
        0i32.to_le_bytes(),
        1u32.to_le_bytes(),
    ]
    .concat();
    let cell = cell_with_grid(&plane, 0x0010_0000);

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
fn parses_a_cell_grid_without_hidden_quadrants() {
    let plane = [(-18i32).to_le_bytes(), 4i32.to_le_bytes()].concat();
    let cell = cell_with_grid(&plane, 0x0010_0001);

    assert_eq!(
        cell.grid,
        Some(CellGrid {
            x: -18,
            y: 4,
            hidden_quadrants: 0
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

#[test]
fn parses_a_water_type() {
    let mut visual = vec![0u8; 196];
    visual[32..36].copy_from_slice(&100.0f32.to_le_bytes());
    visual[36..40].copy_from_slice(&200.0f32.to_le_bytes());
    visual[40..44].copy_from_slice(&[1, 2, 3, 4]);
    visual[44..48].copy_from_slice(&[5, 6, 7, 8]);
    visual[48..52].copy_from_slice(&[9, 10, 11, 12]);
    visual[132..136].copy_from_slice(&0.5f32.to_le_bytes());

    let data = [
        builder::sub(*b"EDID", b"TestWater\0"),
        builder::sub(*b"ANAM", &[50]),
        builder::sub(*b"FNAM", &[2]),
        builder::sub(*b"DATA", &7u16.to_le_bytes()),
        builder::sub(*b"DNAM", &visual),
    ]
    .concat();
    let water = builder::record(*b"WATR", 0, 0x0012_0000, &data);
    let plugin = plugin_with(&water);

    let Record::WaterType { water_type } = lookup(&plugin, 0x0012_0000) else {
        panic!("expected a WATR record");
    };

    assert_eq!(water_type.editor_id.as_deref(), Some("TestWater"));
    assert_eq!(water_type.opacity, 50);
    assert_eq!(water_type.flags, 2);
    assert_eq!(water_type.damage, 7);
    assert_eq!(
        water_type.shallow,
        WaterColor {
            red: 1,
            green: 2,
            blue: 3,
            alpha: 4
        }
    );
    assert_eq!(water_type.fog_near, 100.0);
    assert_eq!(water_type.fog_far, 200.0);
    assert_eq!(water_type.fog_amount, 0.5);
}

#[test]
fn parses_placeable_water() {
    let water: u32 = 0x0014_0100;
    let bounds = [
        (-256i16).to_le_bytes(),
        (-512i16).to_le_bytes(),
        0i16.to_le_bytes(),
        256i16.to_le_bytes(),
        512i16.to_le_bytes(),
        0i16.to_le_bytes(),
    ]
    .concat();
    let mut dnam = 0x1003_0703u32.to_le_bytes().to_vec();
    dnam.extend_from_slice(&water.to_le_bytes());

    let data = [
        builder::sub(*b"EDID", b"TestWaterQuad\0"),
        builder::sub(*b"OBND", &bounds),
        builder::sub(*b"MODL", b"water\\p1x2.nif\0"),
        builder::sub(*b"DNAM", &dnam),
    ]
    .concat();
    let record = builder::record(*b"PWAT", 0, 0x0014_0000, &data);
    let plugin = plugin_with(&record);

    let Record::PlaceableWater { placeable_water } = lookup(&plugin, 0x0014_0000) else {
        panic!("expected a PWAT record");
    };

    assert_eq!(placeable_water.form_id, FormId::from_raw(0x0014_0000));
    assert_eq!(placeable_water.model.as_deref(), Some("water\\p1x2.nif"));
    assert_eq!(placeable_water.water_type, Some(FormId::from_raw(water)));
    assert_eq!(
        placeable_water.bounds,
        Some(ObjectBounds {
            min: Vector3 {
                x: -256.0,
                y: -512.0,
                z: 0.0
            },
            max: Vector3 {
                x: 256.0,
                y: 512.0,
                z: 0.0
            },
        })
    );
}

#[test]
fn parses_worldspace_water_defaults() {
    let parent: u32 = 0x0013_0100;
    let water: u32 = 0x0013_0200;
    let mut defaults = 1000.0f32.to_le_bytes().to_vec();
    defaults.extend_from_slice(&(-2300.0f32).to_le_bytes());

    let data = [
        builder::sub(*b"EDID", b"TestWorld\0"),
        builder::sub(*b"WNAM", &parent.to_le_bytes()),
        builder::sub(*b"PNAM", &8u16.to_le_bytes()),
        builder::sub(*b"NAM2", &water.to_le_bytes()),
        builder::sub(*b"NAM4", &2750.0f32.to_le_bytes()),
        builder::sub(*b"DNAM", &defaults),
    ]
    .concat();
    let world = builder::record(*b"WRLD", 0, 0x0013_0000, &data);
    let plugin = plugin_with(&world);

    let Record::Worldspace { worldspace } = lookup(&plugin, 0x0013_0000) else {
        panic!("expected a WRLD record");
    };

    assert_eq!(worldspace.parent, Some(FormId::from_raw(parent)));
    assert_eq!(worldspace.parent_flags, Some(8));
    assert_eq!(worldspace.water_type, Some(FormId::from_raw(water)));
    assert_eq!(worldspace.lod_water_height, Some(2750.0));
    assert_eq!(worldspace.default_land_height, Some(1000.0));
    assert_eq!(worldspace.default_water_height, Some(-2300.0));
}

#[test]
fn parses_cell_water_fields() {
    let water: u32 = 0x0014_0100;
    let grid = [
        (-18i32).to_le_bytes().as_slice(),
        7i32.to_le_bytes().as_slice(),
        0u32.to_le_bytes().as_slice(),
    ]
    .concat();
    let data = [
        builder::sub(*b"EDID", b"TestCell\0"),
        builder::sub(*b"DATA", &[2]),
        builder::sub(*b"XCLC", &grid),
        builder::sub(*b"XCLW", &2600.0f32.to_le_bytes()),
        builder::sub(*b"XCWT", &water.to_le_bytes()),
    ]
    .concat();
    let cell = builder::record(*b"CELL", 0, 0x0014_0000, &data);
    let plugin = plugin_with(&cell);

    let Record::Cell { cell } = lookup(&plugin, 0x0014_0000) else {
        panic!("expected a CELL record");
    };

    assert!(cell.has_water());
    assert_eq!(cell.water_height, Some(2600.0));
    assert_eq!(cell.water_type, Some(FormId::from_raw(water)));
}
