use openfnv_formats::nif::{BlockId, NifError, NifFile, NifWarning};

use crate::support::{NifBuilder, TestTransform, add_shape, shape_body, triangle_fixture};

#[test]
fn skips_collision_blocks_but_exposes_their_raw_bodies() {
    let mut builder = NifBuilder::new();
    let collision_body = vec![1u8, 2, 3, 4, 5, 6];
    let collision = builder.add_skipped("bhkCollisionObject", collision_body.clone());
    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &triangle_fixture(),
        &[],
    );

    let file = NifFile::parse(builder.build(&[shape])).expect("collision should be skipped");
    let raw = file
        .table()
        .raw_blocks_named("bhkCollisionObject")
        .next()
        .expect("collision body should stay in the table");

    assert_eq!(raw.id, BlockId::from_raw(collision));
    assert!(raw.skipped);
    assert_eq!(raw.body, collision_body.as_slice());
    assert!(
        !file
            .scene()
            .warnings
            .iter()
            .any(|warning| matches!(warning, NifWarning::UnknownBlock { .. }))
    );
}

#[test]
fn warns_when_a_shape_has_no_data_block() {
    let (file, shape) = parse_shape_with_data(None);

    assert!(shape_mesh_is_none(&file, shape));
    assert!(has_warning(&file, |warning| matches!(
        warning,
        NifWarning::MissingShapeData { shape: id, .. } if *id == BlockId::from_raw(0)
    )));
}

#[test]
fn warns_on_a_bad_shape_data_index() {
    let (file, shape) = parse_shape_with_data(Some(999));

    assert!(shape_mesh_is_none(&file, shape));
    assert!(has_warning(&file, |warning| matches!(
        warning,
        NifWarning::InvalidShapeData { data, .. } if data.raw() == 999
    )));
}

#[test]
fn warns_on_an_unknown_block() {
    let mut builder = NifBuilder::new();
    builder.add("NiMysteryBlock", vec![0u8; 4]);

    let file = NifFile::parse(builder.build(&[])).expect("unknown block should be skipped");

    assert!(file.scene().warnings.iter().any(|warning| matches!(
        warning,
        NifWarning::UnknownBlock { type_name, .. } if type_name == "NiMysteryBlock"
    )));
}

#[test]
fn warns_on_a_bad_footer_root() {
    let file = NifFile::parse(NifBuilder::new().build(&[999])).expect("root should not fail");

    assert!(file.scene().roots.is_empty());
    assert!(file.scene().warnings.iter().any(|warning| matches!(
        warning,
        NifWarning::InvalidRoot { reference, .. } if reference.raw() == 999
    )));
}

#[test]
fn rejects_a_truncated_block_with_an_offset() {
    let mut builder = NifBuilder::new();
    builder.add("NiMysteryBlock", vec![0u8; 32]);

    let mut bytes = builder.build(&[]);
    bytes.truncate(bytes.len() - 12);

    match NifFile::parse(bytes) {
        Err(NifError::BlockOverrun { offset, .. }) => assert!(offset > 0),
        other => panic!("expected a block overrun, got {other:?}"),
    }
}

#[test]
fn reads_a_block_body_through_the_table() {
    let mut builder = NifBuilder::new();
    let block = builder.add("NiMysteryBlock", vec![7u8, 8, 9]);

    let file = NifFile::parse(builder.build(&[])).expect("unknown block should be skipped");
    let raw = file
        .table()
        .raw_blocks()
        .next()
        .expect("block should exist");

    assert_eq!(raw.id, BlockId::from_raw(block));
    assert_eq!(raw.body, [7, 8, 9]);
    assert_eq!(raw.size, 3);
    assert_eq!(file.table().block_size(raw.id), Some(3));
    assert_eq!(file.table().type_name(raw.id), Some("NiMysteryBlock"));
}

fn add_shape_with_data(builder: &mut NifBuilder, data: Option<u32>) -> u32 {
    let body = shape_body(builder, None, &TestTransform::default(), data, &[]);

    builder.add("NiTriShape", body)
}

fn parse_shape_with_data(data: Option<u32>) -> (NifFile, BlockId) {
    let mut builder = NifBuilder::new();
    let shape = add_shape_with_data(&mut builder, data);
    let file = NifFile::parse(builder.build(&[shape])).expect("scene should survive");

    (file, BlockId::from_raw(shape))
}

fn shape_mesh_is_none(file: &NifFile, shape: BlockId) -> bool {
    file.scene().shapes[&shape].mesh.is_none()
}

fn has_warning(file: &NifFile, predicate: impl Fn(&NifWarning) -> bool) -> bool {
    file.scene().warnings.iter().any(predicate)
}
