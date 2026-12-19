//! Unit tests for FaceGen triangle morph parsing.

use super::*;

/// Builds one minimal valid FRTRI003 file with two differential morphs.
fn synthetic_tri() -> Vec<u8> {
    let mut bytes = Vec::new();

    bytes.extend_from_slice(b"FRTRI003");

    for value in [3i32, 0, 0, 0, 0, 0, 0, 2, 0, 0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes.extend_from_slice(&[0u8; 16]);

    for index in 0..3 {
        bytes.extend_from_slice(&(index as f32).to_le_bytes());
        bytes.extend_from_slice(&(index as f32 * 2.0).to_le_bytes());
        bytes.extend_from_slice(&(index as f32 * 3.0).to_le_bytes());
    }

    write_morph(
        &mut bytes,
        b"Aah\0",
        0.5,
        &[(2, -4, 6), (1, 2, 3), (0, 0, 0)],
    );
    write_morph(
        &mut bytes,
        b"BigAah\0",
        0.25,
        &[(-2, 4, -6), (0, 0, 0), (4, 0, -2)],
    );

    bytes
}

/// Appends one differential morph section.
fn write_morph(bytes: &mut Vec<u8>, label: &[u8], scale: f32, deltas: &[(i16, i16, i16)]) {
    bytes.extend_from_slice(&(label.len() as i32).to_le_bytes());
    bytes.extend_from_slice(label);
    bytes.extend_from_slice(&scale.to_le_bytes());

    for &(x, y, z) in deltas {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
    }
}

#[test]
fn parses_vertices_and_scales_differential_morphs() {
    let tri = TriFile::parse(&synthetic_tri()).expect("parse synthetic tri");

    assert_eq!(tri.vertex_count(), 3);
    assert_eq!(
        tri.vertex(1),
        Some(openfnv_core::Position::new(1.0, 2.0, 3.0))
    );

    let aah = tri.morph("AAH").expect("aah morph");

    assert_eq!(aah.len(), 3);
    assert_eq!(
        aah[0],
        openfnv_core::Offset {
            x: 1.0,
            y: -2.0,
            z: 3.0
        }
    );
    assert_eq!(
        aah[1],
        openfnv_core::Offset {
            x: 0.5,
            y: 1.0,
            z: 1.5
        }
    );

    let big = tri.morph("bigaah").expect("bigaah morph");

    assert_eq!(
        big[2],
        openfnv_core::Offset {
            x: 1.0,
            y: 0.0,
            z: -0.5
        }
    );
    assert_eq!(
        tri.morph_labels().collect::<Vec<_>>(),
        vec!["aah", "bigaah"]
    );
}

#[test]
fn rejects_bad_magic_and_truncated_tables() {
    let mut bytes = synthetic_tri();

    bytes[0] = b'X';

    let error = TriFile::parse(&bytes).expect_err("bad magic");

    assert!(matches!(error, FaceGenError::BadMagic { .. }));

    let truncated = &synthetic_tri()[..80];

    assert!(matches!(
        TriFile::parse(truncated),
        Err(FaceGenError::Truncated { .. })
    ));
}

#[test]
fn parses_retail_head_speech_morphs_when_available() {
    let Some(plugin) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let Some(data_dir) = plugin.parent() else {
        return;
    };
    let Ok(assets) = openfnv_assets::AssetSource::open(data_dir) else {
        return;
    };
    let Some(bytes) = assets.read_model(r"Characters\Head\headhuman.tri") else {
        return;
    };
    let tri = TriFile::parse(&bytes).expect("parse retail headhuman.tri");

    assert_eq!(tri.vertex_count(), 1211);
    assert!(tri.morph("Aah").is_some());
    assert!(tri.morph("BigAah").is_some());
    assert!(tri.morph("W").is_some());
    assert!(tri.morph("Aah").is_some_and(|deltas| {
        deltas
            .iter()
            .any(|delta| delta.x != 0.0 || delta.y != 0.0 || delta.z != 0.0)
    }));
}
