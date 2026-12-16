//! Precipitation model parser tests.

use openfnv_core::{Direction, Extents, Offset};

use crate::{
    Nif, PrecipitationBillboard, PrecipitationGrowFade, PrecipitationModel, PrecipitationTemplate,
    PrecipitationVolume,
};

use super::precipitation_fixture::{IDENTITY_ROTATION, ROTATION_Z, RateSpec};
use super::precipitation_models::{
    BillboardWrap, BoxOptions, GravitySpec, GrowFadeSpec, RadialShape, box_model, mesh_model,
    radial_model,
};
use super::retail::archive_nif;

fn approx(actual: f32, expected: f32) {
    openfnv_test_support::assert_close(actual, expected, 1e-3);
}

trait Components {
    fn components(&self) -> [f32; 3];
}

impl Components for openfnv_core::Position {
    fn components(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl Components for openfnv_core::Offset {
    fn components(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl Components for openfnv_core::Acceleration {
    fn components(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

fn approx_vec(actual: impl Components, expected: [f32; 3]) {
    let values = actual.components();
    openfnv_test_support::assert_close_vec(
        openfnv_core::Position::new(values[0], values[1], values[2]),
        openfnv_core::Position::new(expected[0], expected[1], expected[2]),
        1e-3,
    );
}

fn parse(bytes: Vec<u8>) -> PrecipitationModel {
    let nif = Nif::from_bytes(bytes).expect("nif");

    nif.parse_precipitation_model().expect("model")
}

fn base_box() -> BoxOptions<'static> {
    BoxOptions {
        texture: "textures\\precip\\rain.dds",
        emitter_translation: Offset::new(0.0, 0.0, 100.0),
        dimensions: Extents::new(8.0, 6.0, 4.0),
        life_span: 2.0,
        birth_rate: RateSpec::Constant { value: 20.0 },
        world_space: false,
        rotation_speed: None,
        gravity: None,
        grow_fade: None,
        billboard: None,
    }
}

#[test]
fn parses_box_model_controller_texture_and_billboard() {
    let mut options = base_box();
    options.rotation_speed = Some(1.5);

    let model = parse(box_model(options));

    assert_eq!(model.systems.len(), 1);

    let system = &model.systems[0];

    assert_eq!(system.billboard, PrecipitationBillboard::CameraUp);
    assert_eq!(
        system.texture.as_deref(),
        Some("textures\\precip\\rain.dds")
    );
    assert!(!system.world_space);
    assert!(!system.rotation_speed.is_nan());
    approx(system.rotation_speed, 1.5);
    assert_eq!(system.gravity, openfnv_core::Acceleration::ZERO);
    assert!(system.grow_fade.is_none());
    approx_vec(system.placement.translation, [0.0; 3]);
    assert_eq!(system.template, PrecipitationTemplate::Quad);
    approx(system.emitter.speed, 3.0);
    approx(system.emitter.initial_radius, 32.0);
    approx(system.emitter.life_span, 2.0);
    assert_eq!(system.emitter.particle_count(), 40);

    let PrecipitationVolume::Box {
        transform,
        width,
        height,
        depth,
    } = &system.emitter.volume
    else {
        panic!("box volume");
    };

    approx_vec(transform.translation, [0.0, 0.0, 100.0]);
    assert_eq!((*width, *height, *depth), (8.0, 6.0, 4.0));
}

#[test]
fn parses_keyed_birth_rate_at_time_zero() {
    let mut options = base_box();
    options.birth_rate = RateSpec::Keyed {
        value: 1.0,
        key: 7.25,
    };

    let model = parse(box_model(options));

    assert_eq!(model.systems.len(), 1);
    assert_eq!(model.systems[0].emitter.particle_count(), 14);
}

#[test]
fn parses_wrapped_billboard_facing_and_world_space_reset() {
    let mut options = base_box();
    options.emitter_translation = Offset::new(0.0, 0.0, 5.0);
    options.dimensions = Extents::new(2.0, 4.0, 6.0);
    options.life_span = 1.0;
    options.birth_rate = RateSpec::Constant { value: 10.0 };
    options.world_space = true;
    options.billboard = Some(BillboardWrap {
        mode: 0,
        translation: Offset::new(10.0, 20.0, 30.0),
        rotation: ROTATION_Z,
    });

    let model = parse(box_model(options));

    let system = &model.systems[0];

    assert_eq!(system.billboard, PrecipitationBillboard::CameraFacing);
    assert!(system.world_space);

    let PrecipitationVolume::Box { transform, .. } = &system.emitter.volume else {
        panic!("box volume");
    };

    approx_vec(transform.translation, [10.0, 20.0, 35.0]);
    approx(transform.rotation.first_row.x, 0.0);
    approx(transform.rotation.first_row.y, 1.0);
    approx(transform.rotation.second_row.x, -1.0);
}

#[test]
fn parses_gravity_grow_fade_and_placement() {
    let mut options = base_box();
    options.gravity = Some(GravitySpec {
        axis: Direction::new(0.0, 0.0, -2.0),
        strength: 5400.0,
    });
    options.grow_fade = Some(GrowFadeSpec {
        grow_time: 0.25,
        fade_time: 0.5,
        base_scale: 0.25,
    });

    let model = parse(box_model(options));
    let system = &model.systems[0];

    approx_vec(system.gravity, [0.0, 0.0, -8640.0]);
    assert_eq!(
        system.grow_fade,
        Some(crate::precipitation::PrecipitationGrowFade {
            grow_time: 0.25,
            fade_time: 0.5,
            base_scale: 0.25,
        })
    );
    approx_vec(system.placement.translation, [0.0; 3]);
}

#[test]
fn non_zero_billboard_mode_keeps_camera_up_billboard() {
    let mut options = base_box();
    options.billboard = Some(BillboardWrap {
        mode: 1,
        translation: Offset::ZERO,
        rotation: IDENTITY_ROTATION,
    });

    let model = parse(box_model(options));

    assert_eq!(model.systems.len(), 1);
    assert_eq!(model.systems[0].billboard, PrecipitationBillboard::CameraUp);
}

#[test]
fn parses_mesh_emitter_and_mesh_particle_template() {
    let model = parse(mesh_model(false));

    assert_eq!(model.systems.len(), 1);

    let system = &model.systems[0];

    assert_eq!(system.emitter.particle_count(), 10);

    let PrecipitationVolume::Mesh {
        mesh,
        emission_type,
        ..
    } = &system.emitter.volume
    else {
        panic!("mesh volume");
    };
    assert_eq!(*emission_type, 3);
    assert_eq!(mesh.positions.len(), 3);
    assert_eq!(
        mesh.bound_center,
        openfnv_core::Position::new(0.5, 0.5, 0.0)
    );
    approx(mesh.bound_radius, 2.0);

    let PrecipitationTemplate::Mesh { geometry } = &system.template else {
        panic!("mesh template");
    };
    assert_eq!(geometry.positions.len(), 3);
    assert_eq!(
        geometry.uvs,
        [
            openfnv_core::TextureCoordinate::new(0.0, 1.0),
            openfnv_core::TextureCoordinate::new(1.0, 1.0),
            openfnv_core::TextureCoordinate::new(1.0, 0.0),
        ]
    );
    assert_eq!(geometry.indices, [0, 1, 2]);
}

#[test]
fn parses_sphere_and_cylinder_volumes() {
    let sphere = parse(radial_model(RadialShape::Sphere { radius: 7.5 }));

    assert_eq!(sphere.systems.len(), 1);
    assert_eq!(sphere.systems[0].emitter.particle_count(), 10);

    let PrecipitationVolume::Sphere { radius, .. } = &sphere.systems[0].emitter.volume else {
        panic!("sphere volume");
    };
    approx(*radius, 7.5);

    let cylinder = parse(radial_model(RadialShape::Cylinder {
        radius: 2.5,
        height: 9.0,
    }));

    assert_eq!(cylinder.systems.len(), 1);

    let PrecipitationVolume::Cylinder { radius, height, .. } = &cylinder.systems[0].emitter.volume
    else {
        panic!("cylinder volume");
    };
    approx(*radius, 2.5);
    approx(*height, 9.0);
}

#[test]
fn skips_mesh_particle_systems_with_strip_templates() {
    let model = parse(mesh_model(true));

    assert!(model.systems.is_empty());
}

#[test]
fn selects_snow_only_by_case_insensitive_model_path() {
    assert!(crate::is_snow_model("Sky\\Snow.NIF"));
    assert!(crate::is_snow_model("sky\\snow.nif"));
    assert!(!crate::is_snow_model("Sky\\Snow.nif.backup"));
    assert!(!crate::is_snow_model("Sky\\Rain.nif"));
    assert_eq!(crate::SNOW_MODEL_PATH, "Sky\\Snow.NIF");
}

fn birth_rates(model: &PrecipitationModel) -> Vec<u16> {
    model
        .systems
        .iter()
        .map(|system| system.emitter.particle_count())
        .collect()
}

fn check_gravity(gravity: openfnv_core::Acceleration) {
    assert!(gravity.x.abs() < 0.01, "{gravity:?}");
    assert!(gravity.y.abs() < 0.01, "{gravity:?}");
    assert!((gravity.z + 8640.0).abs() < 0.01, "{gravity:?}");
}

fn check_one_rain(nif: &Nif, count: u16, texture: &str, grow_fade: Option<PrecipitationGrowFade>) {
    let parsed = nif.parse_precipitation_model().expect("rain");

    assert_eq!(parsed.systems.len(), 1);
    assert_eq!(birth_rates(&parsed), [count]);
    assert_eq!(parsed.systems[0].texture.as_deref(), Some(texture));
    assert_eq!(
        parsed.systems[0].billboard,
        PrecipitationBillboard::CameraUp
    );
    assert_eq!(parsed.systems[0].grow_fade, grow_fade);

    let PrecipitationVolume::Box {
        transform,
        width,
        height,
        depth,
    } = &parsed.systems[0].emitter.volume
    else {
        panic!("box");
    };
    approx_vec(transform.translation, [0.0, 0.0, 0.0]);
    assert_eq!((*width, *height, *depth), (1536.0, 1536.0, 129.28));
    check_gravity(parsed.systems[0].gravity);
    approx_vec(parsed.systems[0].placement.translation, [0.0, 0.0, 1024.0]);
}

fn check_multi_rain(nif: &Nif, grow_fade: Option<PrecipitationGrowFade>) {
    let parsed = nif.parse_precipitation_model().expect("rain2");

    assert_eq!(parsed.systems.len(), 3);
    assert_eq!(birth_rates(&parsed), [225, 375, 225]);
    assert!(parsed.systems.iter().all(|system| system.world_space));
    assert!(
        parsed
            .systems
            .iter()
            .all(|system| system.grow_fade == grow_fade)
    );

    let PrecipitationVolume::Box { transform, .. } = &parsed.systems[0].emitter.volume else {
        panic!("box");
    };
    approx_vec(transform.translation, [1536.0, 128.0, 1024.0]);
    approx(transform.rotation.first_row.y, 1.0);
    check_gravity(parsed.systems[0].gravity);
    approx_vec(parsed.systems[0].placement.translation, [0.0; 3]);
    assert_eq!(
        parsed.systems[0].texture.as_deref(),
        Some("textures\\nvdlc02\\sky\\NVDLC02Rain.dds")
    );
}

#[test]
fn parses_the_retail_dlc_rain_models_when_available() {
    let Some(rain) = archive_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain.nif",
    ) else {
        return;
    };
    check_one_rain(&rain, 300, "textures\\nvdlc02\\sky\\NVDLC02Rain.dds", None);

    let Some(rain2) = archive_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain2.nif",
    ) else {
        return;
    };
    check_multi_rain(&rain2, None);

    let Some(rain_up) = archive_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rainup.nif",
    ) else {
        return;
    };
    let grow = Some(PrecipitationGrowFade {
        grow_time: 0.16666667,
        fade_time: 0.0,
        base_scale: 0.0,
    });
    check_one_rain(
        &rain_up,
        150,
        "textures\\nvdlc02\\sky\\NVDLC02RainUp.dds",
        grow,
    );

    let Some(rain_up2) = archive_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rainup2.nif",
    ) else {
        return;
    };

    check_multi_rain(&rain_up2, grow);
}
