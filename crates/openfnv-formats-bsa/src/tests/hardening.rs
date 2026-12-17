//! Allocation, count-limit, truncation and mutation tests for the BSA reader.

use openfnv_test_support::write_temp;

use super::synthetic::Builder;
use super::*;
use crate::archive::MAX_DECOMPRESSED_BYTES;

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn first_file_record_offset(bytes: &[u8]) -> usize {
    let flags = read_u32(bytes, 12);
    let folder_count = read_u32(bytes, 16) as usize;
    let folder_name_bytes = read_u32(bytes, 24) as usize;
    let folder_names = if flags & 0x1 != 0 {
        folder_count + folder_name_bytes
    } else {
        0
    };

    36 + folder_count * 16 + folder_names
}

fn first_data_offset(bytes: &[u8]) -> usize {
    let record = first_file_record_offset(bytes);

    read_u32(bytes, record + 12) as usize
}

fn open_bytes(bytes: &[u8]) -> Result<Archive, BsaError> {
    let (_dir, path) = write_temp("malformed.bsa", bytes);

    Archive::open(&path)
}

fn read_first_file(bytes: &[u8], name: &str) -> Result<Vec<u8>, BsaError> {
    let (_dir, path) = write_temp(name, bytes);

    let archive = Archive::open(&path)?;

    archive.read(&apath("textures\\foo.dds"))
}

#[test]
fn rejects_absurd_header_counts_and_name_tables() {
    let base = Builder::new().file("textures", "foo.dds", b"hello").write();

    for (offset, value) in [
        (16, u32::MAX),
        (20, u32::MAX),
        (24, u32::MAX),
        (28, u32::MAX),
    ] {
        let mut bytes = base.clone();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(matches!(open_bytes(&bytes), Err(BsaError::Invalid { .. })));
    }

    let mut moderate = base;
    moderate[16..20].copy_from_slice(&1000u32.to_le_bytes());
    assert!(matches!(
        open_bytes(&moderate),
        Err(BsaError::Invalid { .. })
    ));
}

#[test]
fn rejects_truncation_at_table_and_header_boundaries() {
    let empty = Builder::new().write();
    assert!(open_bytes(&empty).is_ok());

    for cut in [0usize, 4, 35] {
        assert!(open_bytes(&empty[..cut]).is_err());
    }

    let base = Builder::new().file("textures", "foo.dds", b"hello").write();
    let record = first_file_record_offset(&base);

    for cut in [record, record + 8, record + 15] {
        assert!(open_bytes(&base[..cut]).is_err());
    }
}

#[test]
fn rejects_oversized_payload_ranges_before_allocating() {
    let base = Builder::new().file("textures", "foo.dds", b"hello").write();
    let record = first_file_record_offset(&base);
    let mut oversized_size = base.clone();
    oversized_size[record + 8..record + 12].copy_from_slice(&0x3fff_ffffu32.to_le_bytes());
    assert!(matches!(
        read_first_file(&oversized_size, "huge-size.bsa"),
        Err(BsaError::Invalid { .. })
    ));

    let mut far_offset = base;
    far_offset[record + 12..record + 16].copy_from_slice(&0x7fff_ffffu32.to_le_bytes());
    assert!(matches!(
        read_first_file(&far_offset, "far-offset.bsa"),
        Err(BsaError::Invalid { .. })
    ));
}

#[test]
fn rejects_an_embedded_name_larger_than_its_record() {
    let base = Builder::new()
        .file("textures", "foo.dds", b"embedded")
        .embedded_names()
        .write();
    let record = first_file_record_offset(&base);
    let mut bytes = base;

    bytes[record + 8..record + 12].copy_from_slice(&1u32.to_le_bytes());

    assert!(matches!(open_bytes(&bytes), Err(BsaError::Invalid { .. })));
}

#[test]
fn rejects_compressed_sizes_above_the_decompression_limit() {
    let base = Builder::new()
        .compressed_file("textures", "foo.dds", b"compressed payload")
        .write();
    let start = first_data_offset(&base);
    let limit = u32::try_from(MAX_DECOMPRESSED_BYTES).expect("limit fits");
    let mut at_limit = base.clone();

    at_limit[start..start + 4].copy_from_slice(&limit.to_le_bytes());
    assert!(matches!(
        read_first_file(&at_limit, "at-limit.bsa"),
        Err(BsaError::SizeMismatch { expected, .. }) if expected == u64::from(limit)
    ));

    let mut over_limit = base;

    over_limit[start..start + 4].copy_from_slice(&(limit + 1).to_le_bytes());
    assert!(matches!(
        read_first_file(&over_limit, "over-limit.bsa"),
        Err(BsaError::DecompressedTooLarge { expected, limit: max, .. })
            if expected == u64::from(limit + 1) && max == MAX_DECOMPRESSED_BYTES
    ));
}

#[test]
fn reads_every_layout_without_changing_payloads() {
    for compressed_default in [false, true] {
        for embedded in [false, true] {
            let mut builder = Builder::new();
            builder.compressed_default = compressed_default;
            builder.embedded_names = embedded;

            let builder = builder.file("textures", "a.dds", b"first payload").file(
                "meshes",
                "b.nif",
                b"second payload",
            );
            let (_dir, archive) = open(&builder);

            assert_eq!(read(&archive, "textures\\a.dds"), b"first payload");
            assert_eq!(read(&archive, "meshes\\b.nif"), b"second payload");
        }
    }
}

#[test]
fn seeded_mutations_keep_archive_reads_bounded() {
    let base = Builder::new()
        .file("textures", "foo.dds", b"plain payload")
        .compressed_file("textures", "bar.dds", b"compressed payload")
        .embedded_names()
        .write();
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("mutated.bsa");
    let mut state = 0xfeed_beefu32;

    for _ in 0..64 {
        let mut bytes = base.clone();

        for _ in 0..2 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);

            let index = (state as usize) % bytes.len();
            bytes[index] ^= (state >> 24) as u8;
        }

        std::fs::write(&path, &bytes).expect("write");

        if let Ok(archive) = Archive::open(&path) {
            check_mutated_archive(&archive);
        }
    }
}

fn check_mutated_archive(archive: &Archive) {
    for path in archive.list_all() {
        let _ = archive.read(&path);
    }
}
