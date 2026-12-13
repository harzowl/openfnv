//! Synthetic and retail NIF container tests.

use openfnv_formats_bsa::{Archive, ArchivePath};

use crate::{Nif, NifError};

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u8_string(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.push(value.len() as u8);
    bytes.extend_from_slice(value);
}

fn push_u32_string(bytes: &mut Vec<u8>, value: &[u8]) {
    push_u32(bytes, value.len() as u32);
    bytes.extend_from_slice(value);
}

fn push_f32(bytes: &mut Vec<u8>, value: f32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

struct Spec<'a> {
    version: u32,
    endian: u8,
    user: u32,
    bs: u32,
    type_index: u16,
    root: u32,
    type_name: &'a [u8],
    body: &'a [u8],
}

impl Default for Spec<'static> {
    fn default() -> Self {
        Self {
            version: 0x1402_0007,
            endian: 1,
            user: 11,
            bs: 34,
            type_index: 0,
            root: 0,
            type_name: b"NiNode\0",
            body: &[1, 2, 3, 4],
        }
    }
}

fn build_nif(spec: Spec<'_>) -> Vec<u8> {
    let mut bytes = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();

    push_u32(&mut bytes, spec.version);
    bytes.push(spec.endian);
    push_u32(&mut bytes, spec.user);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, spec.bs);
    push_u8_string(&mut bytes, b"a\0");
    push_u8_string(&mut bytes, b"\0");
    push_u8_string(&mut bytes, b"\0");
    push_u16(&mut bytes, 1);
    push_u32_string(&mut bytes, spec.type_name);
    push_u16(&mut bytes, spec.type_index);
    push_u32(&mut bytes, spec.body.len() as u32);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 16);
    push_u32_string(&mut bytes, b"Root\0");
    push_u32(&mut bytes, 0);
    bytes.extend_from_slice(spec.body);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, spec.root);

    bytes
}

fn nif(version: u32, endian: u8, user: u32, bs: u32, type_index: u16, root: u32) -> Vec<u8> {
    build_nif(Spec {
        version,
        endian,
        user,
        bs,
        type_index,
        root,
        ..Spec::default()
    })
}

fn geometry_prefix(vertex_count: u16) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_u16(&mut body, vertex_count);
    body.push(0);
    body.push(0);
    body.push(1);

    body
}

fn push_vec3(body: &mut Vec<u8>, value: [f32; 3]) {
    for part in value {
        push_f32(body, part);
    }
}

fn finish_geometry(body: &mut Vec<u8>, center: [f32; 3], radius: f32) {
    push_u16(body, 0);
    body.push(0);
    push_vec3(body, center);
    push_f32(body, radius);
    body.push(0);
    push_u16(body, 0);
    push_u32(body, u32::MAX);
}

fn push_points(body: &mut Vec<u8>, points: &[u16]) {
    body.push(1);

    for point in points {
        push_u16(body, *point);
    }
}

fn triangle_body() -> Vec<u8> {
    let mut body = geometry_prefix(3);

    for value in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        push_vec3(&mut body, value);
    }

    finish_geometry(&mut body, [0.0, 0.0, 0.0], 1.0);
    push_u16(&mut body, 1);
    push_u32(&mut body, 3);
    push_points(&mut body, &[0, 1, 2]);
    push_u16(&mut body, 0);

    body
}

fn strips_body() -> Vec<u8> {
    let mut body = geometry_prefix(4);

    for value in [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ] {
        push_vec3(&mut body, value);
    }

    finish_geometry(&mut body, [0.0, 0.0, 0.0], 2.0);
    push_u16(&mut body, 2);
    push_u16(&mut body, 1);
    push_u16(&mut body, 4);
    push_points(&mut body, &[0, 1, 2, 3]);

    body
}

fn node_body() -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_u32(&mut body, 0);
    push_u32(&mut body, u32::MAX);
    push_u32(&mut body, 0x0008_000e);

    for value in [1.0f32, 2.0, 3.0] {
        push_f32(&mut body, value);
    }

    for value in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] {
        push_f32(&mut body, value);
    }

    push_f32(&mut body, 2.0);
    push_u32(&mut body, 0);
    push_u32(&mut body, u32::MAX);
    push_u32(&mut body, 1);
    push_u32(&mut body, 0);
    push_u32(&mut body, 0);

    body
}

#[test]
fn parses_the_minimal_container() {
    let nif = Nif::from_bytes(nif(0x1402_0007, 1, 11, 34, 0, 0)).expect("nif");

    assert_eq!(nif.version(), 0x1402_0007);
    assert_eq!(nif.user_version(), 11);
    assert_eq!(nif.bs_version(), 34);
    assert_eq!(nif.block_types(), ["NiNode"]);
    assert_eq!(nif.strings(), ["Root"]);
    assert_eq!(nif.blocks().len(), 1);
    assert_eq!(nif.roots(), [0]);
    assert_eq!(nif.block_type(nif.blocks()[0]), Some("NiNode"));
    assert_eq!(nif.block_body(nif.blocks()[0]), [1, 2, 3, 4]);
    assert!(!nif.blocks()[0].skipped());
}

#[test]
fn parses_a_scene_node() {
    let bytes = build_nif(Spec {
        body: &node_body(),
        ..Spec::default()
    });
    let nif = Nif::from_bytes(bytes).expect("nif");
    let node = nif
        .parse_node(nif.blocks()[0])
        .expect("parse")
        .expect("node");

    assert_eq!(node.name.as_deref(), Some("Root"));
    assert!(node.extra_data.is_empty());
    assert_eq!(node.controller, None);
    assert_eq!(node.flags, 0x0008_000e);
    assert_eq!(node.translation, [1.0, 2.0, 3.0]);
    assert_eq!(node.rotation[0], [1.0, 0.0, 0.0]);
    assert_eq!(node.rotation[1], [0.0, 1.0, 0.0]);
    assert_eq!(node.rotation[2], [0.0, 0.0, 1.0]);
    assert_eq!(node.scale, 2.0);
    assert!(node.properties.is_empty());
    assert_eq!(node.collision, None);
    assert_eq!(node.children, [0]);
    assert!(node.effects.is_empty());
}

fn geometry(type_name: &[u8], body: &[u8]) -> crate::GeometryData {
    let bytes = build_nif(Spec {
        type_name,
        body,
        ..Spec::default()
    });
    let nif = Nif::from_bytes(bytes).expect("nif");

    nif.parse_geometry_data(nif.blocks()[0])
        .expect("parse")
        .expect("geometry")
}

#[test]
fn parses_triangle_geometry() {
    let data = geometry(b"NiTriShapeData\0", &triangle_body());

    assert_eq!(data.positions.len(), 3);
    assert!(data.normals.is_empty());
    assert!(data.uvs.is_empty());
    assert_eq!(data.indices, [0, 1, 2]);
    assert_eq!(data.bound_radius, 1.0);
}

#[test]
fn expands_a_strip() {
    let data = geometry(b"NiTriStripsData\0", &strips_body());

    assert_eq!(data.positions.len(), 4);
    assert_eq!(data.indices, [0, 1, 2, 1, 3, 2]);
}

#[test]
fn honours_the_skip_flag() {
    let nif = Nif::from_bytes(nif(0x1402_0007, 1, 11, 34, 0x8000, 0)).expect("nif");

    assert!(nif.blocks()[0].skipped());
    assert_eq!(nif.blocks()[0].type_index(), 0);
}

#[test]
fn rejects_a_bad_version() {
    assert!(matches!(
        Nif::from_bytes(nif(0x1401_0007, 1, 11, 34, 0, 0)),
        Err(NifError::UnsupportedVersion { .. })
    ));
}

#[test]
fn rejects_a_bad_endian_flag() {
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 0, 11, 34, 0, 0)),
        Err(NifError::UnsupportedEndian { .. })
    ));
}

#[test]
fn rejects_a_bad_user_version() {
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 1, 12, 34, 0, 0)),
        Err(NifError::UnsupportedUserVersion { .. })
    ));
}

#[test]
fn accepts_the_supported_stream_range() {
    assert!(Nif::from_bytes(nif(0x1402_0007, 1, 11, 21, 0, 0)).is_ok());
    assert!(Nif::from_bytes(nif(0x1402_0007, 1, 11, 34, 0, 0)).is_ok());
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 1, 11, 20, 0, 0)),
        Err(NifError::UnsupportedBsVersion { .. })
    ));
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 1, 11, 35, 0, 0)),
        Err(NifError::UnsupportedBsVersion { .. })
    ));
}

#[test]
fn rejects_an_invalid_block_type() {
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 1, 11, 34, 1, 0)),
        Err(NifError::InvalidBlockType { .. })
    ));
}

#[test]
fn rejects_an_invalid_root() {
    assert!(matches!(
        Nif::from_bytes(nif(0x1402_0007, 1, 11, 34, 0, 1)),
        Err(NifError::InvalidRoot { .. })
    ));
}

#[test]
fn rejects_a_truncated_file() {
    let mut bytes = nif(0x1402_0007, 1, 11, 34, 0, 0);
    bytes.truncate(bytes.len() - 2);

    assert!(matches!(
        Nif::from_bytes(bytes),
        Err(NifError::UnexpectedEof { .. })
    ));
}

#[test]
fn rejects_a_missing_format_line() {
    assert!(matches!(
        Nif::from_bytes(b"not a nif".to_vec()),
        Err(NifError::MissingFormatLine)
    ));
}

#[test]
fn reads_a_real_mesh_from_the_retail_archive() {
    let Some(path) = openfnv_test_support::game_data_file("Fallout - Meshes.bsa") else {
        return;
    };
    let archive = Archive::open(&path).expect("open archive");
    let path = ArchivePath::parse(r"meshes\ammo\10mmammo.nif").expect("path");
    let entry = archive.find(&path).expect("mesh");
    let bytes = archive.read_entry(entry).expect("read mesh");
    let nif = Nif::from_bytes(bytes).expect("parse mesh");

    assert_eq!(nif.version(), 0x1402_0007);
    assert!(!nif.block_types().is_empty());
    assert!(!nif.blocks().is_empty());

    let root = nif
        .parse_node(nif.blocks()[nif.roots()[0]])
        .expect("parse root")
        .expect("root node");

    assert_eq!(root.name.as_deref(), Some("44MagnumAmmoBox"));
    assert_eq!(root.collision, Some(5));
    assert!(root.children.contains(&6));

    let data_block = nif
        .blocks()
        .iter()
        .copied()
        .find(|block| nif.block_type(*block) == Some("NiTriStripsData"))
        .expect("geometry data");
    let data = nif
        .parse_geometry_data(data_block)
        .expect("parse geometry")
        .expect("geometry");

    assert_eq!(data.positions.len(), 24);
    assert_eq!(data.normals.len(), 24);
    assert_eq!(data.tangents.len(), 24);
    assert_eq!(data.bitangents.len(), 24);
    assert_eq!(data.uvs.len(), 24);
    assert!(data.colors.is_empty());
    assert!(!data.indices.is_empty());
    assert_eq!(data.indices.len() % 3, 0);
}
