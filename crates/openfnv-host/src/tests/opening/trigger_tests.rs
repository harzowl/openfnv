//! Retail opening trigger bounds decoding checks.

use openfnv_data::PrimitiveKind;

use super::load_retail_world_and_assets;

/// Asserts a decoded vector triple is within a small tolerance.
fn assert_triple(actual: [f32; 3], expected: [f32; 3], label: &str) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!(
            (actual - expected).abs() < 0.01,
            "{label}: {actual} vs {expected}"
        );
    }
}

/// Editor IDs with expected `XPRM` and `OBND` half extents.
const EXPECTATIONS: [(&str, [f32; 3], [f32; 3]); 4] = [
    (
        "VCG01DocMitchellCouchTrigger",
        [151.37, 104.38, 66.5],
        [128.0, 84.0, 50.0],
    ),
    (
        "VCG01DocMitchellChairTrigger",
        [75.66, 58.03, 66.42],
        [53.0, 56.0, 50.0],
    ),
    (
        "VCG01VigorTesterTrigger",
        [215.99, 92.8, 100.0],
        [96.0, 92.0, 100.0],
    ),
    (
        "GSDocMitchellExitTrigger",
        [80.41, 104.69, 140.0],
        [80.0, 104.0, 140.0],
    ),
];

#[test]
fn retail_opening_triggers_decode_box_primitives_and_base_bounds() {
    let Some((world, _assets)) = load_retail_world_and_assets() else {
        return;
    };

    for (editor_id, expected_primitive, expected_base) in EXPECTATIONS {
        let (primitive, bounds) = world
            .references()
            .find_map(|(_, reference)| {
                let data = world.static_data(reference.base())?;

                if data.editor_id.as_deref() != Some(editor_id) {
                    return None;
                }

                let form = world.form_data(reference.form())?.id();

                Some((
                    world.reference_primitive(form)?,
                    world.reference_base_bounds(form)?,
                ))
            })
            .unwrap_or_else(|| panic!("missing {editor_id} trigger"));

        assert_eq!(primitive.kind, PrimitiveKind::Box);

        let half = primitive.half_extents;
        assert_triple(
            [half.x, half.y, half.z],
            expected_primitive,
            &format!("{editor_id} primitive"),
        );

        let half = bounds.half_extents();
        assert_triple(
            [half.x, half.y, half.z],
            expected_base,
            &format!("{editor_id} base"),
        );
    }
}
