//! Shared helpers for opening retail model placement checks.

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_models::{ModelCache, reference_placements};
use openfnv_world::World;

/// Returns the reference form, base form and placed model paths for one editor ID.
pub(super) fn placed_models(world: &World, reference_name: &str) -> (FormId, FormId, Vec<String>) {
    let reference_form = world
        .reference_by_editor_id(reference_name)
        .unwrap_or_else(|| panic!("missing reference {reference_name}"));
    let base = world
        .reference_base(reference_form)
        .unwrap_or_else(|| panic!("missing base for {reference_name}"));
    let handle = world
        .form(reference_form)
        .and_then(|form| world.reference_by_form(form))
        .and_then(|handle| world.reference(handle))
        .unwrap_or_else(|| panic!("missing placed reference {reference_name}"));
    let mut placements = Vec::new();

    reference_placements(world, handle, &mut placements);

    let models = placements.into_iter().map(|value| value.model).collect();

    (reference_form, base, models)
}

/// Asserts that the model path loads a render scene with at least one mesh.
pub(super) fn assert_model_renders(cache: &ModelCache, assets: &AssetSource, model_path: &str) {
    let model = cache
        .model(assets, model_path)
        .unwrap_or_else(|| panic!("missing model {model_path}"));
    let scene = model
        .scene()
        .unwrap_or_else(|| panic!("bad scene {model_path}"));

    assert!(!scene.meshes.is_empty(), "{model_path}");
}
