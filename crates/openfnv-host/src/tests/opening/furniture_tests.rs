//! Retail furniture record and placement checks.

use openfnv_assets::AssetSource;
use openfnv_models::ModelCache;
use openfnv_world::World;

use super::load_retail_world_and_assets;
use super::support::{assert_model_renders, placed_models};

/// Asserts one furniture reference decodes, places and renders its base model.
fn assert_furniture(
    world: &World,
    assets: &AssetSource,
    cache: &ModelCache,
    reference_name: &str,
    base_name: &str,
    model_path: &str,
) {
    let (reference_form, base, models) = placed_models(world, reference_name);
    let furniture = world
        .furniture_by_form(base)
        .unwrap_or_else(|| panic!("missing furniture record {base_name}"));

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
        models
            .iter()
            .any(|model| model.eq_ignore_ascii_case(model_path)),
        "missing placement for {model_path}"
    );

    assert_model_renders(cache, assets, model_path);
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
