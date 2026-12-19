//! Container and header tests.

use super::super::*;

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
