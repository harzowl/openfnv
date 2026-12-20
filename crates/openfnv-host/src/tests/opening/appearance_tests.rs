//! Retail resolved actor appearance inputs, FaceGen bases and attachments.

use openfnv_assets::AssetSource;
use openfnv_core::{ByteRgba, FormId};
use openfnv_formats_facegen::{EgmFile, EgtFile};
use openfnv_models::{
    ModelCache, RaceActorPart, actor_facegen_values, actor_hair_color, actor_mesh_visible,
    hair_actor_part, race_actor_parts, race_body_facegen_model,
};
use openfnv_world::World;

use super::load_retail_world_and_assets;

/// Returns one base-form reference's actor base and editor id for assertions.
fn actor_base<'a>(world: &'a World, reference_name: &str) -> (&'a openfnv_data::ActorBase, FormId) {
    let reference = world
        .reference_by_editor_id(reference_name)
        .unwrap_or_else(|| panic!("missing reference {reference_name}"));
    let base = world
        .reference_base(reference)
        .unwrap_or_else(|| panic!("missing base for {reference_name}"));
    let data = world
        .actor_base_by_form(base)
        .unwrap_or_else(|| panic!("missing actor base for {reference_name}"));

    (data, base)
}

/// Loaded Doc Mitchell appearance records and archive source.
pub(super) struct DocAppearance {
    /// Retail world containing resolved actor records.
    pub(super) world: World,

    /// Retail asset source for models and textures.
    pub(super) assets: AssetSource,

    /// Resolved Doc actor base record.
    pub(super) actor: openfnv_data::ActorBase,

    /// Doc actor base FormID.
    pub(super) base: FormId,

    /// Doc race FormID.
    pub(super) race: FormId,

    /// Whether Doc's actor base is female.
    pub(super) female: bool,

    /// Combined race and actor FaceGen coordinates.
    pub(super) facegen: openfnv_data::FaceGenValues,
}

/// Loads Doc Mitchell's retail actor base and race identity.
pub(super) fn doc_appearance() -> Option<DocAppearance> {
    let (world, assets) = load_retail_world_and_assets()?;
    let (actor, base) = actor_base(&world, "DocMitchellREF");
    let race = actor.race?;
    let female = actor.is_female();
    let facegen = actor_facegen_values(&world, base, female);
    let actor = actor.clone();

    Some(DocAppearance {
        world,
        assets,
        actor,
        base,
        race,
        female,
        facegen,
    })
}

/// Asserts each named texture exists in the retail texture archives.
fn assert_textures_exist(assets: &AssetSource, textures: &[&str]) {
    for texture in textures {
        assert!(assets.read_texture(texture).is_some(), "missing {texture}");
    }
}

/// Collects visible and hidden mesh names for one actor part.
pub(super) fn mesh_visibility(
    cache: &ModelCache,
    assets: &AssetSource,
    part: &RaceActorPart,
    wearing_headgear: bool,
) -> (Vec<String>, Vec<String>) {
    let model = cache
        .model(assets, &part.model)
        .unwrap_or_else(|| panic!("missing actor model {}", part.model));
    let scene = model
        .scene()
        .unwrap_or_else(|| panic!("bad actor scene {}", part.model));
    let mut visible = Vec::new();
    let mut hidden = Vec::new();

    for mesh in &scene.meshes {
        let name = mesh.name.clone().unwrap_or_default();

        if actor_mesh_visible(part.kind, mesh.name.as_deref(), wearing_headgear) {
            visible.push(name.to_ascii_lowercase());
        } else {
            hidden.push(name.to_ascii_lowercase());
        }
    }

    (visible, hidden)
}

#[test]
fn doc_resolves_retail_hair_eye_skin_and_appearance_inputs() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance { world, base, .. } = fixture;

    assert_eq!(
        actor_hair_color(&world, base),
        ByteRgba::new(191, 183, 183, 255)
    );

    let values = fixture.facegen;

    assert_eq!(values.symmetric_shape.len(), 50);
    assert_eq!(values.asymmetric_shape.len(), 30);
    assert_eq!(values.symmetric_texture.len(), 50);
    assert!((values.symmetric_shape[0] - 0.105_403_5).abs() < 1.0e-5);
    assert!(values.symmetric_texture[0] < -1.0);
    assert!(values.asymmetric_shape.iter().all(|value| *value == 0.0));
}

#[test]
fn doc_resolves_retail_part_skin_textures() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance {
        world,
        race,
        female,
        ..
    } = fixture;
    let race_parts = race_actor_parts(&world, race, female);
    let texture_for = |suffix: &str| {
        race_parts
            .iter()
            .find(|part| part.model.to_ascii_lowercase().ends_with(suffix))
            .and_then(|part| part.texture.as_deref())
    };

    assert_eq!(
        texture_for(r"head\headhuman.nif"),
        Some(r"Characters\Male\HeadHumanOld.dds")
    );
    assert_eq!(
        texture_for(r"head\mouthhuman.nif"),
        Some(r"Characters\Mouth\MouthHuman.dds")
    );
    assert_eq!(
        texture_for(r"_male\upperbody.nif"),
        Some(r"Characters\Male\UpperBodyMale.dds")
    );
    assert_eq!(
        texture_for(r"_male\lefthand.nif"),
        Some(r"Characters\Male\HandMale.dds")
    );
}

#[test]
fn doc_resolves_retail_hair_eye_and_body_facegen_assets() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance {
        world,
        assets,
        actor,
        race,
        ..
    } = fixture;
    let eyes = actor.eyes.expect("Doc eyes");
    let eye_texture = world
        .eyes_by_form(eyes)
        .and_then(|eyes| eyes.texture.clone())
        .expect("Doc eye texture");

    assert_eq!(eye_texture, r"Characters\Eyes\EyeBlue.dds");

    let hair = actor.hair.expect("Doc hair");
    let hair_part =
        hair_actor_part(&world, hair, r"Characters\Head\HeadHuman.NIF").expect("Doc hair part");

    assert_eq!(hair_part.model, r"Characters\Hair\HairBase.NIF");
    assert_eq!(
        hair_part.texture.as_deref(),
        Some(r"Characters\Hair\HairBalding.dds")
    );
    assert!(
        race_body_facegen_model(&world, race, false).is_some_and(
            |model| model.eq_ignore_ascii_case(r"Characters\_Male\UpperBodyHumanMale.egt")
        )
    );
    assert_textures_exist(
        &assets,
        &[
            r"Characters\Male\HeadHumanOld.dds",
            r"Characters\Mouth\MouthHuman.dds",
            r"Characters\Male\UpperBodyMale.dds",
            r"Characters\Male\HandMale.dds",
            &eye_texture,
            r"Characters\Hair\HairBalding.dds",
        ],
    );
}

#[test]
fn doc_retail_facegen_shape_moves_the_head_mesh() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance { assets, .. } = fixture;
    let values = fixture.facegen;
    let egm_bytes = assets
        .read_model(r"Characters\Head\HeadHuman.egm")
        .expect("head egm bytes");
    let egm = EgmFile::parse(&egm_bytes).expect("parse head egm");
    let cache = ModelCache::default();
    let head_model = cache
        .model(&assets, r"Characters\Head\HeadHuman.NIF")
        .expect("head model");
    let head_mesh = &head_model.scene().expect("head scene").meshes[0];
    let morphed = egm.morphed_positions(
        &head_mesh.geometry.positions,
        &values.symmetric_shape,
        &values.asymmetric_shape,
    );
    let moved = morphed
        .iter()
        .zip(&head_mesh.geometry.positions)
        .filter(|(left, right)| {
            (left.x - right.x).abs() > 1.0e-3
                || (left.y - right.y).abs() > 1.0e-3
                || (left.z - right.z).abs() > 1.0e-3
        })
        .count();

    assert_eq!(morphed.len(), head_mesh.geometry.positions.len());
    assert!(moved > 100, "head shape moved {moved} vertices");
}

#[test]
fn doc_retail_facegen_modulation_matches_skin_bases() {
    let Some(fixture) = doc_appearance() else {
        return;
    };
    let DocAppearance { assets, .. } = fixture;
    let values = fixture.facegen;
    let head_egt_bytes = assets
        .read_model(r"Characters\Head\HeadHuman.egt")
        .expect("head egt bytes");
    let head_egt = EgtFile::parse(&head_egt_bytes).expect("parse head egt");
    let head_mod = head_egt.texture(&values.symmetric_texture);

    assert_eq!(head_mod.sample(0, 0, 0), Some(123));
    assert_eq!(head_mod.sample(0, 0, 1), Some(116));
    assert_eq!(head_mod.sample(0, 0, 2), Some(110));

    let body_egt_bytes = assets
        .read_model(r"Characters\_Male\UpperBodyHumanMale.egt")
        .expect("body egt bytes");
    let body_egt = EgtFile::parse(&body_egt_bytes).expect("parse body egt");
    let body_mod = body_egt.texture(&values.symmetric_texture);

    for (x, y) in [(0, 0), (16, 16), (31, 31)] {
        assert_eq!(body_mod.sample(x, y, 0), Some(118));
        assert_eq!(body_mod.sample(x, y, 1), Some(111));
        assert_eq!(body_mod.sample(x, y, 2), Some(105));
    }
}
