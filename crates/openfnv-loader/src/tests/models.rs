//! Retail component checks for model-bearing reference kinds.

use openfnv_data::RecordKind;

use super::load_set;

#[test]
fn loads_model_components_for_model_bearing_reference_kinds() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };

    for (kind, signature) in [
        (RecordKind::Activator, "ACTI"),
        (RecordKind::TalkingActivator, "TACT"),
        (RecordKind::Terminal, "TERM"),
        (RecordKind::PlaceableWater, "PWAT"),
        (RecordKind::Tree, "TREE"),
    ] {
        let (form, model) = world
            .forms()
            .filter(|(_, form)| form.kind() == kind)
            .find_map(|(handle, form)| {
                world
                    .model_path(handle)
                    .map(|model| (form.id(), model.to_string()))
            })
            .unwrap_or_else(|| panic!("missing model for {kind:?}"));

        assert!(!model.is_empty(), "{kind:?}");
        assert_eq!(world.form_type_signature(form), Some(signature));
    }

    assert!(world.forms().any(|(handle, form)| {
        form.kind() == RecordKind::Item && world.model_path(handle).is_some()
    }));
}
