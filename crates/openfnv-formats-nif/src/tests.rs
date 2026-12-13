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

fn nif(version: u32, endian: u8, user: u32, bs: u32, type_index: u16, root: u32) -> Vec<u8> {
    let mut bytes = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();

    push_u32(&mut bytes, version);
    bytes.push(endian);
    push_u32(&mut bytes, user);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, bs);
    push_u8_string(&mut bytes, b"a\0");
    push_u8_string(&mut bytes, b"\0");
    push_u8_string(&mut bytes, b"\0");
    push_u16(&mut bytes, 1);
    push_u32_string(&mut bytes, b"NiNode\0");
    push_u16(&mut bytes, type_index);
    push_u32(&mut bytes, 4);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 16);
    push_u32_string(&mut bytes, b"Root\0");
    push_u32(&mut bytes, 0);
    bytes.extend_from_slice(&[1, 2, 3, 4]);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, root);

    bytes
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
}
