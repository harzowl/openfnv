//! Retail opening model placement checks for activator and clutter references.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_models::{ModelCache, reference_placements};

use super::load_retail_world_and_assets;
use super::support::{assert_model_renders, placed_models};

#[test]
fn opening_places_activator_and_clutter_reference_models() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let cache = ModelCache::default();

    for (reference_name, signature, model_path) in [
        (
            "VCG01VigorTesterREF",
            "ACTI",
            r"architecture\Goodsprings\NV_VitoMaticVigorTester_Cabinet02.NIF",
        ),
        (
            "DocMitchellDresserRef",
            "CONT",
            r"Clutter\GunCabinet\GunCabinet01.NIF",
        ),
    ] {
        let (_, base, models) = placed_models(&world, reference_name);

        assert_eq!(world.form_type_signature(base), Some(signature));
        assert!(
            world
                .form(base)
                .and_then(|handle| world.model_path(handle))
                .is_some_and(|model| model.eq_ignore_ascii_case(model_path)),
            "{reference_name} model"
        );
        assert!(
            models
                .iter()
                .any(|model| model.eq_ignore_ascii_case(model_path)),
            "missing placement for {reference_name}"
        );

        assert_model_renders(&cache, &assets, model_path);
    }
}

#[test]
fn opening_doc_house_places_every_model_bearing_reference() {
    let Some((world, _assets)) = load_retail_world_and_assets() else {
        return;
    };
    let cell = world
        .cell_by_id(FormId::from_raw(0x0010_3df9))
        .expect("Doc Mitchell cell");
    let mut checked = 0usize;
    let mut missing = Vec::new();

    for reference_handle in world.cell(cell).expect("cell").references() {
        if !world.reference_enabled(*reference_handle) {
            continue;
        }

        let reference = world.reference(*reference_handle).expect("reference");
        let base = reference.base();
        let Some(base_data) = world.form_data(base) else {
            continue;
        };

        if matches!(
            base_data.kind(),
            RecordKind::ActorBase | RecordKind::StaticCollection
        ) {
            continue;
        }

        let Some(model) = world.model_path(base) else {
            continue;
        };

        if model.to_ascii_lowercase().contains("marker") {
            continue;
        }

        checked += 1;

        let mut placements = Vec::new();
        reference_placements(&world, reference, &mut placements);

        if !placements
            .iter()
            .any(|placement| placement.model.eq_ignore_ascii_case(model))
        {
            missing.push(model.to_string());
        }
    }

    assert!(checked > 250, "checked only {checked} references");
    assert!(missing.is_empty(), "missing placements: {missing:?}");
}

#[test]
fn retail_tree_references_are_placed_with_their_speed_tree_models() {
    let Some((world, _assets)) = load_retail_world_and_assets() else {
        return;
    };
    let reference = world
        .references()
        .find_map(|(_, reference)| {
            let base = reference.base();
            let data = world.form_data(base)?;

            (data.kind() == RecordKind::Tree).then_some(reference)
        })
        .expect("tree reference");
    let mut placements = Vec::new();

    reference_placements(&world, reference, &mut placements);

    assert!(
        placements
            .iter()
            .any(|placement| placement.model.to_ascii_lowercase().ends_with(".spt")),
        "missing tree placement"
    );
}
