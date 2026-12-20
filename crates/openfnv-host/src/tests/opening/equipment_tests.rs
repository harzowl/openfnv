//! Retail worn-equipment selection and model coverage checks.

use openfnv_core::FormId;
use openfnv_models::{
    ActorPartKind, ModelCache, actor_equipment, actor_equipment_parts, equipment_parts_for_items,
};

use super::load_retail_world_and_assets;

/// Asserts every part model parses to at least one render mesh.
fn assert_models_render(
    assets: &openfnv_assets::AssetSource,
    parts: &[openfnv_models::RaceActorPart],
) {
    let cache = ModelCache::default();

    for part in parts {
        let model = cache
            .model(assets, &part.model)
            .unwrap_or_else(|| panic!("missing equipment model {}", part.model));
        let scene = model
            .scene()
            .unwrap_or_else(|| panic!("equipment scene failed {}", part.model));

        assert!(
            !scene.meshes.is_empty(),
            "empty equipment model {}",
            part.model
        );
    }
}

/// Returns lowercase model paths for one part list.
fn lowercase_models(parts: &[openfnv_models::RaceActorPart]) -> Vec<String> {
    parts
        .iter()
        .map(|part| part.model.to_ascii_lowercase())
        .collect()
}

#[test]
fn doc_worn_equipment_includes_outfit_and_armor_addon_models() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let doc = world.reference_by_editor_id("DocMitchellREF").expect("Doc");
    let base = world.reference_base(doc).expect("Doc base");
    let equipment = actor_equipment(&world, base, false);
    let parts = actor_equipment_parts(&world, base, false);
    let models = lowercase_models(&parts);

    assert_eq!(equipment.occupied_slots, 0x1c);
    assert!(!equipment.wearing_headgear());
    assert_eq!(parts.len(), 3, "{models:?}");
    assert!(
        parts
            .iter()
            .all(|part| part.kind == ActorPartKind::Equipment),
        "{models:?}"
    );
    assert!(models.contains(&r"armor\republicans\republican_02.nif".to_string()));
    assert!(models.contains(&r"armor\mechanist\glovemr.nif".to_string()));
    assert!(models.contains(&r"armor\mechanist\gloveml.nif".to_string()));
    assert_models_render(&assets, &parts);
}

#[test]
fn easy_pete_wears_hat_and_outfit_with_held_weapon() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let pete = world
        .reference_by_editor_id("EasyPeteREF")
        .expect("Easy Pete");
    let base = world.reference_base(pete).expect("Easy Pete base");
    let equipment = actor_equipment(&world, base, false);
    let parts = equipment.parts.clone();
    let models = lowercase_models(&parts);
    let weapon = parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Weapon)
        .expect("dynamite weapon part");

    assert!(equipment.wearing_headgear());
    assert!(models.contains(&r"armor\headgear\cowboyhat\cowboyhat2.nif".to_string()));
    assert!(models.contains(&r"armor\republicans\republican_02.nif".to_string()));
    assert_eq!(
        weapon.model.to_ascii_lowercase(),
        r"weapons\1handgrenadethrow\dynamite.nif"
    );
    assert_eq!(
        weapon
            .bone_attachment
            .as_ref()
            .map(|attachment| attachment.bone.as_str()),
        Some("Weapon")
    );
    assert!(weapon.bone_attachment.as_ref().is_some_and(|attachment| {
        attachment
            .model
            .eq_ignore_ascii_case(r"Characters\_Male\Skeleton.NIF")
    }));
    assert_models_render(&assets, &parts);
}

#[test]
fn player_equipped_inventory_selects_suit_pipboy_and_glove_models() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let items = [
        FormId::from_raw(0x0010_4184),
        FormId::from_raw(0x0001_5038),
        FormId::from_raw(0x0002_5b83),
    ];
    let male = equipment_parts_for_items(
        &world,
        &items,
        false,
        Some(r"Characters\_Male\Skeleton.NIF"),
    );
    let female =
        equipment_parts_for_items(&world, &items, true, Some(r"Characters\_Male\Skeleton.NIF"));
    let male_models = lowercase_models(&male);
    let female_models = lowercase_models(&female);

    assert!(male_models.contains(&r"armor\vaultsuit\m\outfit.nif".to_string()));
    assert!(male_models.contains(&r"pipboy3000\pipboyarm.nif".to_string()));
    assert!(male_models.contains(&r"characters\_male\lefthandpipboyglove.nif".to_string()));
    assert!(female_models.contains(&r"armor\vaultsuit\f\outfit.nif".to_string()));
    assert!(female_models.contains(&r"pipboy3000\pipboyarmfemale.nif".to_string()));
    assert!(
        female_models.contains(&r"characters\_male\femalelefthandpipboyglove1st.nif".to_string())
    );
    assert_models_render(&assets, &male);
    assert_models_render(&assets, &female);
}

#[test]
fn conflicting_armor_slots_keep_the_first_worn_item() {
    let Some((world, _assets)) = load_retail_world_and_assets() else {
        return;
    };
    let items = [FormId::from_raw(0x000e_f1cc), FormId::from_raw(0x0010_4184)];
    let parts = equipment_parts_for_items(
        &world,
        &items,
        false,
        Some(r"Characters\_Male\Skeleton.NIF"),
    );
    let models = lowercase_models(&parts);

    assert!(models.contains(&r"armor\republicans\republican_02.nif".to_string()));
    assert!(!models.contains(&r"armor\vaultsuit\m\outfit.nif".to_string()));
}
