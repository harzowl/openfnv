//! Unit tests for FaceGen triangle morph parsing.

use super::*;

/// Opens the retail asset source for env-gated FaceGen format tests.
fn retail_assets() -> Option<openfnv_assets::AssetSource> {
    let plugin = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let data_dir = plugin.parent()?;

    openfnv_assets::AssetSource::open(data_dir).ok()
}

/// Appends signed-short morph deltas as little-endian triples.
fn write_deltas(bytes: &mut Vec<u8>, deltas: &[(i16, i16, i16)]) {
    for &(x, y, z) in deltas {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
        bytes.extend_from_slice(&z.to_le_bytes());
    }
}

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
    write_deltas(bytes, deltas);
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
    let Some(assets) = retail_assets() else {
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

/// Appends one EGM mode with a scale and per-vertex signed-short deltas.
fn write_egm_mode(bytes: &mut Vec<u8>, scale: f32, deltas: &[(i16, i16, i16)]) {
    bytes.extend_from_slice(&scale.to_le_bytes());
    write_deltas(bytes, deltas);
}

/// Builds one minimal FREGM002 file with one symmetric and one asymmetric mode.
fn synthetic_egm() -> Vec<u8> {
    let mut bytes = Vec::new();

    bytes.extend_from_slice(b"FREGM002");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&0x1122_3344u32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 40]);
    write_egm_mode(&mut bytes, 0.5, &[(2, -4, 6), (0, 0, 0)]);
    write_egm_mode(&mut bytes, 0.25, &[(-2, 4, -6), (4, 0, -2)]);

    bytes
}

#[test]
fn parses_egm_modes_and_applies_weighted_offsets() {
    let file = EgmFile::parse(&synthetic_egm()).expect("parse synthetic egm");

    assert_eq!(file.vertex_count(), 2);
    assert_eq!(file.symmetric_mode_count(), 1);
    assert_eq!(file.asymmetric_mode_count(), 1);

    let base = [
        openfnv_core::Position::new(1.0, 2.0, 3.0),
        openfnv_core::Position::new(4.0, 5.0, 6.0),
        openfnv_core::Position::new(7.0, 8.0, 9.0),
    ];
    let morphed = file.morphed_positions(&base, &[1.0], &[1.0]);

    assert_eq!(morphed[0], openfnv_core::Position::new(1.5, 1.0, 4.5));
    assert_eq!(morphed[1], openfnv_core::Position::new(5.0, 5.0, 5.5));
    assert_eq!(morphed[2], base[2]);
    assert_eq!(file.morphed_positions(&base, &[0.0], &[0.0]), base);
}

#[test]
fn rejects_invalid_egm_headers_and_sizes() {
    let mut bytes = synthetic_egm();
    bytes[0] = b'X';

    assert!(matches!(
        EgmFile::parse(&bytes),
        Err(FaceGenError::BadMagic { .. })
    ));

    let truncated = &synthetic_egm()[..40];

    assert!(matches!(
        EgmFile::parse(truncated),
        Err(FaceGenError::Truncated { .. })
    ));
    assert!(EgmFile::parse(&synthetic_egm()[..80]).is_err());

    let mut extra = synthetic_egm();
    extra.push(0);

    assert!(EgmFile::parse(&extra).is_err());
}

/// Appends one EGT mode with a scale and per-row signed byte planes.
fn write_egt_mode(bytes: &mut Vec<u8>, scale: f32, width: usize, height: usize, rows: &[[i8; 3]]) {
    let stride = width.div_ceil(8) * 8;
    bytes.extend_from_slice(&scale.to_le_bytes());

    for channel in 0..3 {
        for row in rows.iter().take(height) {
            for _ in 0..width {
                bytes.push(row[channel] as u8);
            }

            bytes.extend(std::iter::repeat_n(0u8, stride - width));
        }
    }
}

/// Builds one minimal FREGT003 file with one symmetric and one asymmetric mode.
fn synthetic_egt() -> Vec<u8> {
    let mut bytes = Vec::new();

    bytes.extend_from_slice(b"FREGT003");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&5u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&81u32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 36]);
    write_egt_mode(&mut bytes, 0.5, 5, 2, &[[10, 20, 30], [40, 50, 60]]);
    write_egt_mode(&mut bytes, 0.25, 5, 2, &[[0, 0, 0], [0, 0, 0]]);

    bytes
}

#[test]
fn parses_egt_modes_and_generates_row_flipped_modulation() {
    let file = EgtFile::parse(&synthetic_egt()).expect("parse synthetic egt");

    assert_eq!(file.dimensions(), (5, 2));
    assert_eq!(file.symmetric_mode_count(), 1);
    assert_eq!(file.asymmetric_mode_count(), 1);

    let texture = file.texture(&[1.0]);

    assert_eq!((texture.width(), texture.height()), (5, 2));
    assert_eq!(texture.sample(0, 0, 0), Some(137));
    assert_eq!(texture.sample(0, 0, 1), Some(140));
    assert_eq!(texture.sample(0, 0, 2), Some(142));
    assert_eq!(texture.sample(0, 1, 0), Some(130));
    assert_eq!(texture.sample(0, 1, 1), Some(132));
    assert_eq!(texture.sample(0, 1, 2), Some(135));
    assert_eq!(texture.sample_at(0.1, 0.25), [137, 140, 142]);
    assert_eq!(texture.sample_at(0.1, 0.75), [130, 132, 135]);
}

#[test]
fn rejects_invalid_egt_headers_and_sizes() {
    let mut bytes = synthetic_egt();
    bytes[0] = b'X';

    assert!(matches!(
        EgtFile::parse(&bytes),
        Err(FaceGenError::BadMagic { .. })
    ));
    assert!(matches!(
        EgtFile::parse(&synthetic_egt()[..40]),
        Err(FaceGenError::Truncated { .. })
    ));
    assert!(EgtFile::parse(&synthetic_egt()[..100]).is_err());

    let mut extra = synthetic_egt();
    extra.push(0);

    assert!(EgtFile::parse(&extra).is_err());
}

#[test]
fn parses_retail_head_shape_and_head_and_body_texture_bases() {
    let Some(assets) = retail_assets() else {
        return;
    };
    let egm_bytes = assets
        .read_model(r"Characters\Head\HeadHuman.egm")
        .expect("retail head egm");
    let egm = EgmFile::parse(&egm_bytes).expect("parse retail head egm");

    assert_eq!(egm.vertex_count(), 1449);
    assert_eq!(egm.symmetric_mode_count(), 50);
    assert_eq!(egm.asymmetric_mode_count(), 30);

    let egt_bytes = assets
        .read_model(r"Characters\Head\HeadHuman.egt")
        .expect("retail head egt");
    let egt = EgtFile::parse(&egt_bytes).expect("parse retail head egt");

    assert_eq!(egt.dimensions(), (256, 256));
    assert_eq!(egt.symmetric_mode_count(), 50);
    assert_eq!(egt.asymmetric_mode_count(), 0);

    let body_bytes = assets
        .read_model(r"Characters\_Male\UpperBodyHumanMale.egt")
        .expect("retail body egt");
    let body = EgtFile::parse(&body_bytes).expect("parse retail body egt");

    assert_eq!(body.dimensions(), (32, 32));
    assert_eq!(body.symmetric_mode_count(), 50);
    assert_eq!(body.asymmetric_mode_count(), 0);
}
