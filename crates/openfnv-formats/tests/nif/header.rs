use openfnv_formats::nif::{NifError, NifFile};

use crate::support::NifBuilder;

#[test]
fn reads_a_valid_header() {
    let builder = NifBuilder::new().with_bs_version(34);
    let bytes = builder.build(&[]);
    let file = NifFile::parse(bytes).expect("header should parse");

    assert_eq!(file.header().version, 0x1402_0007);
    assert_eq!(file.header().endian, 1);
    assert_eq!(file.header().user_version, 11);
    assert_eq!(file.header().bs_version, 34);
    assert_eq!(file.header().block_count, 0);
    assert_eq!(file.table().block_count(), 0);
    assert!(file.scene().roots.is_empty());
}

#[test]
fn rejects_an_unknown_file_version() {
    let bytes = NifBuilder::new().with_version(0x1402_0006).build(&[]);

    assert!(matches!(
        NifFile::parse(bytes),
        Err(NifError::UnsupportedVersion { .. })
    ));
}

#[test]
fn rejects_a_big_endian_file() {
    let bytes = NifBuilder::new().with_endian(0).build(&[]);

    assert!(matches!(
        NifFile::parse(bytes),
        Err(NifError::UnsupportedEndian { .. })
    ));
}

#[test]
fn rejects_an_unknown_user_version() {
    let bytes = NifBuilder::new().with_user_version(10).build(&[]);

    assert!(matches!(
        NifFile::parse(bytes),
        Err(NifError::UnsupportedUserVersion { .. })
    ));
}

#[test]
fn rejects_a_bs_version_below_the_range() {
    let bytes = NifBuilder::new().with_bs_version(20).build(&[]);

    assert!(matches!(
        NifFile::parse(bytes),
        Err(NifError::UnsupportedBsVersion { .. })
    ));
}

#[test]
fn rejects_a_bs_version_above_the_range() {
    let bytes = NifBuilder::new().with_bs_version(35).build(&[]);

    assert!(matches!(
        NifFile::parse(bytes),
        Err(NifError::UnsupportedBsVersion { .. })
    ));
}
