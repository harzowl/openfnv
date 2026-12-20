//! Retail actor part visibility, skin flags and skinned head attachments.

use openfnv_models::{ActorPartKind, ModelCache, actor_render_parts, race_actor_parts};
use openfnv_render::{BlendMode, Compare, RenderMaterial};

use super::appearance_tests::{DocAppearance, doc_appearance, mesh_visibility};
use super::{doc_actor_fixture, load_retail_world_and_assets};

#[test]
fn doc_body_underwear_and_skin_shapes_follow_the_skin_shader_flag() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance {
        world,
        assets,
        base,
        race,
        ..
    } = fixture;

    assert_eq!(race_actor_parts(&world, race, false).len(), 10);

    let cache = ModelCache::default();
    let body_model = cache
        .model(&assets, r"characters\_Male\UpperBody.nif")
        .expect("male upper body model");
    let body_scene = body_model.scene().expect("male upper body scene");
    let mut checked = 0usize;

    for mesh in &body_scene.meshes {
        let flags = mesh
            .material
            .shader
            .as_ref()
            .map_or(0, |shader| shader.shader_flags);
        let skin = flags & (1 << 10) != 0;

        match mesh.name.as_deref() {
            Some("Arms:1") => {
                assert!(skin, "skin arms lack skin flag: {flags:#x}");
                checked += 1;
            }
            Some("Arms:0") => {
                assert!(!skin, "underwear arms carry skin flag: {flags:#x}");
                checked += 1;
            }
            _ => {}
        }
    }

    assert_eq!(checked, 2);

    let equipment = openfnv_models::actor_equipment(&world, base, false);

    assert_eq!(equipment.occupied_slots, 0x1c);
    assert!(!equipment.wearing_headgear());
}

#[test]
fn doc_parts_hide_covered_body_parts_and_dismemberment_caps() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance {
        world,
        assets,
        base,
        ..
    } = fixture;
    let (parts, equipment) = actor_render_parts(&world, base).expect("Doc render parts");

    assert_eq!(equipment.occupied_slots, 0x1c);
    assert!(!equipment.wearing_headgear());
    assert!(equipment.occupies(2) && equipment.occupies(3) && equipment.occupies(4));
    assert!(parts.iter().all(|part| part.kind != ActorPartKind::Body));
    assert!(parts.iter().any(|part| {
        part.kind == ActorPartKind::Hair
            && part
                .model
                .eq_ignore_ascii_case(r"Characters\Hair\HairBase.NIF")
    }));

    let cache = ModelCache::default();
    let mut hidden = 0usize;
    let mut visible_count = 0usize;

    for part in &parts {
        let (visible, skipped) = mesh_visibility(&cache, &assets, part, false);

        hidden += skipped.len();
        visible_count += visible.len();

        if part.kind == ActorPartKind::Hair {
            assert_eq!(visible, ["nohat"], "{}", part.model);
            assert_eq!(skipped, ["hat"], "{}", part.model);
        }

        assert!(
            !visible.iter().any(|name| name.starts_with("meatcap")
                || matches!(
                    name.as_str(),
                    "bodycaps" | "limbcaps" | "meathead01" | "meatneck01"
                )),
            "gore cap visible in {}: {visible:?}",
            part.model
        );
    }

    assert_eq!(hidden, 5);
    assert_eq!(visible_count, 12, "Doc visible meshes");
}

#[test]
fn doc_attached_face_parts_use_the_skinned_head_bone() {
    let Some((_world, assets, reference_z, placements)) = doc_actor_fixture() else {
        return;
    };
    let cache = ModelCache::default();
    let head_placement = placements
        .iter()
        .find(|placement| placement.model.to_ascii_lowercase().contains("headhuman"))
        .expect("head placement");
    let head_model = cache
        .model(&assets, &head_placement.model)
        .expect("head model");
    let bone = head_model
        .node_matrix("Bip01 Head")
        .expect("head bone matrix");
    let inverse = head_model
        .inverse_bind("Bip01 Head")
        .expect("head skin inverse bind");
    let install = openfnv_models::multiply(bone, &inverse);

    for suffix in ["mouthhuman", "eyeleft", "eyeright"] {
        let placement = placements
            .iter()
            .find(|placement| placement.model.to_ascii_lowercase().contains(suffix))
            .unwrap_or_else(|| panic!("missing {suffix} placement"));
        let model = cache.model(&assets, &placement.model).expect("part model");
        let mesh = &model.scene().expect("part scene").meshes[0];
        let world_matrix = openfnv_models::multiply(
            &openfnv_models::multiply(&placement.transform, &install),
            &mesh.world,
        );

        for position in &mesh.geometry.positions {
            let point = world_matrix.transform_point(*position);
            let z = point.z - reference_z;

            assert!(
                point.x.abs() < 7.0
                    && (-9.0..12.0).contains(&point.y)
                    && (104.0..130.0).contains(&z),
                "{suffix} vertex outside head bounds: {point:?} z={z}"
            );
        }
    }
}

#[test]
fn easy_pete_uses_the_same_part_assembly_and_headgear_hair_selection() {
    let Some((world, assets)) = load_retail_world_and_assets() else {
        return;
    };
    let (parts, equipment) = actor_render_parts(
        &world,
        world
            .reference_base(
                world
                    .reference_by_editor_id("EasyPeteREF")
                    .expect("Easy Pete"),
            )
            .expect("Easy Pete base"),
    )
    .expect("Easy Pete render parts");

    assert!(equipment.wearing_headgear());
    assert!(equipment.occupies(2));
    assert!(parts.iter().all(|part| part.kind != ActorPartKind::Body));

    let cache = ModelCache::default();
    let mut hair_checked = 0usize;

    for part in &parts {
        let (visible, _) = mesh_visibility(&cache, &assets, part, true);

        assert!(!visible.iter().any(|name| name.starts_with("meatcap")));

        if part.kind == ActorPartKind::Hair {
            assert!(!visible.iter().any(|name| name == "nohat"), "{visible:?}");
            assert!(visible.iter().any(|name| name == "hat"), "{visible:?}");
            hair_checked += 1;
        }
    }

    assert_eq!(hair_checked, 1);
}

#[test]
fn doc_hair_uses_the_retail_alpha_cutout_material() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance {
        world,
        assets,
        base,
        ..
    } = fixture;
    let (parts, _) = actor_render_parts(&world, base).expect("Doc render parts");
    let hair = parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Hair)
        .expect("Doc hair part");
    let cache = ModelCache::default();
    let model = cache.model(&assets, &hair.model).expect("hair model");
    let scene = model.scene().expect("hair scene");
    let mut checked = 0usize;

    for mesh in &scene.meshes {
        let material = RenderMaterial::from_nif(&mesh.material);

        assert_eq!(material.state.blend, BlendMode::Opaque);

        let test = material.state.alpha_test.expect("hair alpha test");
        assert_eq!(test.function, Compare::Greater);
        assert_eq!(test.threshold, 0x80);
        checked += 1;
    }

    assert_eq!(checked, 2);
}
