//! Retail furniture record and placement checks.

use openfnv_assets::AssetSource;
use openfnv_models::{ModelCache, reference_placements};
use openfnv_world::World;

use super::load_retail_world_and_assets;

/// Asserts one furniture reference decodes, places and renders its base model.
fn assert_furniture(
    world: &World,
    assets: &AssetSource,
    cache: &ModelCache,
    reference_name: &str,
    base_name: &str,
    model_path: &str,
) {
    let reference_form = world
        .reference_by_editor_id(reference_name)
        .unwrap_or_else(|| panic!("missing {reference_name}"));
    let base = world
        .reference_base(reference_form)
        .unwrap_or_else(|| panic!("missing {reference_name} base"));
    let furniture = world
        .furniture_by_form(base)
        .unwrap_or_else(|| panic!("missing furniture record {base_name}"));
    let handle = world
        .form(reference_form)
        .and_then(|form| world.reference_by_form(form))
        .and_then(|handle| world.reference(handle))
        .unwrap_or_else(|| panic!("missing reference {reference_name}"));
    let mut placements = Vec::new();

    reference_placements(world, handle, &mut placements);

    assert_eq!(furniture.editor_id.as_deref(), Some(base_name));
    assert!(
        furniture
            .model
            .as_deref()
            .is_some_and(|model| model.eq_ignore_ascii_case(model_path))
    );
    assert!(furniture.bounds.is_some());
    assert_eq!(world.form_type_signature(reference_form), Some("REFR"));
    assert_eq!(world.form_type_signature(base), Some("FURN"));
    assert!(
        placements
            .iter()
            .any(|placement| placement.model.eq_ignore_ascii_case(model_path)),
        "missing placement for {model_path}"
    );

    let model = cache
        .model(assets, model_path)
        .unwrap_or_else(|| panic!("missing furniture model {model_path}"));
    let scene = model
        .scene()
        .unwrap_or_else(|| panic!("bad furniture scene {model_path}"));

    assert!(!scene.meshes.is_empty(), "{model_path}");
}

#[test]
fn opening_furniture_records_decode_and_render_couch_and_chair() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let cache = ModelCache::default();

    assert_furniture(
        &world,
        &assets,
        &cache,
        "DocMitchellCouchREF",
        "VCG01DocMitchellCouch",
        r"Furniture\Suburban\SubCouchDirty01.NIF",
    );
    assert_furniture(
        &world,
        &assets,
        &cache,
        "DocMitchellChairREF",
        "SubChairDirtyF",
        r"Furniture\Suburban\SubChairDirty01.NIF",
    );
}
