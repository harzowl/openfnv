//! Retail scene extraction.

use std::sync::Arc;
use std::time::{Duration, Instant};

use openfnv_assets::AssetSource;
use openfnv_formats_esm::PluginSet;
use openfnv_loader::Loader;
use openfnv_world::World;

use crate::WorldScene;

/// Exterior cell radius from the default schema setting.
fn default_radius() -> i32 {
    openfnv_settings::Settings::default().graphics.cell_radius()
}

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// Finds one placed reference by FormID.
fn reference_for(world: &World, raw: u32) -> Option<&openfnv_world::Reference> {
    let form = world.form(openfnv_core::FormId::from_raw(raw))?;
    let handle = world.reference_by_form(form)?;

    world.reference(handle)
}

/// Returns a reference position and its world-space colliders.
fn reference_colliders(
    world: &World,
    assets: &AssetSource,
    raw: u32,
) -> Option<(openfnv_data::Vector3, Vec<crate::StaticCollider>)> {
    let reference = reference_for(world, raw)?;
    let mut cache = crate::ColliderCache::default();
    let colliders = crate::collision::colliders_for_reference(world, reference, assets, &mut cache);

    Some((reference.data().transform.position, colliders))
}

/// Returns the placed world-space meshes of one static or door reference.
fn reference_meshes(world: &World, assets: &AssetSource, raw: u32) -> Option<Vec<Vec<[f32; 3]>>> {
    let reference = reference_for(world, raw)?;
    let model = world.static_data(reference.base())?.model.as_deref()?;
    let scene = crate::scene::world::load_scene(assets, model)?;
    let placed = crate::place_scene(&scene, reference.data());

    Some(
        placed
            .iter()
            .map(|mesh| {
                crate::Vertex::from_mesh(mesh)
                    .into_iter()
                    .map(|vertex| vertex.position)
                    .collect()
            })
            .collect(),
    )
}

/// Returns whether a vertex is within collider-test tolerance of another.
fn nearby(left: [f32; 3], right: [f32; 3]) -> bool {
    (left[0] - right[0]).abs() < 0.01
        && (left[1] - right[1]).abs() < 0.01
        && (left[2] - right[2]).abs() < 0.01
}

/// Returns whether the scene contains every placed mesh of a reference.
fn scene_contains(scene: &WorldScene, meshes: &[Vec<[f32; 3]>]) -> bool {
    !meshes.is_empty()
        && meshes.iter().all(|vertices| {
            scene.meshes.iter().any(|mesh| {
                mesh.vertices.len() == vertices.len()
                    && mesh
                        .vertices
                        .iter()
                        .zip(vertices)
                        .all(|(vertex, expected)| nearby(vertex.position, *expected))
            })
        })
}

/// Returns a collider's world-space vertices.
fn collider_vertices(collider: &crate::StaticCollider) -> &[[f32; 3]] {
    match &collider.shape {
        crate::ColliderShape::Hull { vertices }
        | crate::ColliderShape::Trimesh { vertices, .. } => vertices,
        _ => &[],
    }
}

/// Returns whether every vertex of one collider appears in another set.
fn collider_is_included(door: &crate::StaticCollider, window: &[crate::StaticCollider]) -> bool {
    collider_vertices(door).iter().all(|door_vertex| {
        window.iter().any(|collider| {
            collider_vertices(collider)
                .iter()
                .any(|window_vertex| nearby(*door_vertex, *window_vertex))
        })
    })
}

pub(super) fn goodsprings_world() -> Option<(World, AssetSource, openfnv_world::CellHandle)> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let data_dir = path.parent()?.to_path_buf();
    let set = PluginSet::open([path]).ok()?;
    let mut world = World::new();

    Loader::load_set(&set, &mut world).ok()?;

    let assets = AssetSource::open(&data_dir).ok()?;
    let cell = world.cell_by_id(openfnv_core::FormId::from_raw(GOODSPRINGS))?;

    Some((world, assets, cell))
}

/// Builds the Goodsprings scene with a fresh cache.
fn goodsprings_scene(world: &World, assets: &AssetSource) -> WorldScene {
    let mut scenes = crate::SceneCache::default();

    WorldScene::build(
        world,
        openfnv_core::FormId::from_raw(GOODSPRINGS),
        assets,
        &mut scenes,
        default_radius(),
    )
    .expect("scene")
}

#[test]
fn builds_the_goodsprings_scene_when_available() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let scene = goodsprings_scene(&world, &assets);

    assert!(scene.terrain >= 4, "{} terrain meshes", scene.terrain);
    assert!(scene.meshes.len() > 10, "too few meshes");
    assert!(scene.textures.len() > 1, "no static texture resolved");
    assert!(scene.textured > 0, "no textured draw");
    assert!(scene.skipped < 20, "{} models failed", scene.skipped);

    for mesh in &scene.meshes {
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());

        if let Some(texture) = mesh.texture {
            assert!(texture < scene.textures.len());
        }
    }
}

#[test]
fn resolves_prospector_saloon_interior_lighting() {
    let Some((world, _assets, _cell)) = goodsprings_world() else {
        return;
    };
    let saloon = world
        .cell_by_id(openfnv_core::FormId::from_raw(0x0010_6185))
        .expect("Prospector Saloon interior");
    let lighting = world
        .cell(saloon)
        .and_then(|cell| cell.lighting())
        .expect("XCLL");
    let look = crate::sky::SkyLook::for_cell(&world, saloon, 10.0).expect("interior look");
    let fog = look.fog.expect("interior fog");
    let light = look.sun_look.light;

    assert_eq!(lighting.ambient.to_array(), [30, 41, 77, 0]);
    assert_eq!(lighting.directional.to_array(), [26, 32, 49, 0]);
    assert_eq!(lighting.fog.to_array(), [55, 55, 94, 0]);
    assert!(look.interior);
    assert!(look.sky.ambient[2] > look.sky.ambient[1]);
    assert_eq!(fog.near, 64.0);
    assert_eq!(fog.far, 3750.0);
    assert_eq!(fog.power, 1.25);
    assert!(fog.color[2] > fog.color[1]);
    assert!((light[0] - 0.342).abs() < 0.01, "{light:?}");
    assert!(light[1].abs() < 1e-5, "{light:?}");
    assert!((light[2] - 0.939_692_6).abs() < 0.01, "{light:?}");
}

fn goodsprings_sun_look(hour: f32) -> Option<(crate::sky::SkyLook, AssetSource)> {
    let (world, assets, cell) = goodsprings_world()?;
    let look = crate::sky::SkyLook::for_cell(&world, cell, hour)?;

    Some((look, assets))
}

#[test]
fn resolves_the_goodsprings_sun_direction() {
    let Some((look, _assets)) = goodsprings_sun_look(11.0) else {
        return;
    };
    let sun = look.sun_look.light;

    assert!((sun[0] - 0.850_390_4).abs() < 1e-4, "{sun:?}");
    assert!((sun[1] - 0.372_045_8).abs() < 1e-4, "{sun:?}");
    assert!((sun[2] - 0.372_045_8).abs() < 1e-4, "{sun:?}");
}

#[test]
fn resolves_goodsprings_sun_billboards_and_textures() {
    let Some((look, assets)) = goodsprings_sun_look(11.0) else {
        return;
    };
    let sun = &look.sun_look;

    assert!(
        sun.base_texture
            .as_deref()
            .is_some_and(|path| path.eq_ignore_ascii_case("Sky\\Sun.dds")),
        "{:?}",
        sun.base_texture
    );
    assert!(
        sun.glare_texture
            .as_deref()
            .is_some_and(|path| path.eq_ignore_ascii_case("Sky\\NV_sunglare.dds")),
        "{:?}",
        sun.glare_texture
    );
    assert!((sun.disc_alpha - 1.0).abs() < 1e-6, "{}", sun.disc_alpha);
    assert!(
        sun.glare_alpha > 0.0 && sun.glare_alpha < 1.0,
        "{}",
        sun.glare_alpha
    );
    assert!(sun.billboard[2] > 0.0, "{:?}", sun.billboard);

    for path in [
        sun.base_texture.as_deref().expect("base path"),
        sun.glare_texture.as_deref().expect("glare path"),
    ] {
        let bytes = assets
            .read_texture(path)
            .or_else(|| assets.read_archive_path(path))
            .expect("sun texture");
        let dds = openfnv_formats_dds::Dds::from_bytes(bytes).expect("sun dds");

        assert!(dds.width() > 0 && dds.height() > 0);
    }
}

#[test]
fn loads_the_retail_sky_models_when_available() {
    let Some((_world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let atmosphere =
        crate::scene::world::load_scene(&assets, "Sky\\Atmosphere.nif").expect("atmosphere");
    assert_eq!(atmosphere.meshes.len(), 1);
    assert_eq!(
        atmosphere.meshes[0]
            .material
            .sky
            .as_ref()
            .map(|sky| sky.kind),
        Some(2)
    );

    let radius = crate::sky::dome::scene_radius(&atmosphere);
    assert!((radius - 502.98).abs() < 1.0, "{radius}");

    let clouds = crate::scene::world::load_scene(&assets, "Sky\\Clouds.nif").expect("clouds");
    assert_eq!(clouds.meshes.len(), 4);
    assert!(
        clouds.meshes.iter().all(|mesh| mesh
            .material
            .sky
            .as_ref()
            .is_some_and(|sky| sky.kind == 3))
    );
}

#[test]
fn loads_the_vulture_no_lighting_model() {
    let Some((_world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let scene = crate::scene::world::load_scene(&assets, "effects\\ambient\\fxvulturesnv.nif")
        .expect("vulture model");

    assert!(!scene.meshes.is_empty());

    for mesh in &scene.meshes {
        assert!(mesh.material.no_lighting.is_some());

        let path = mesh
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.first())
            .expect("base texture");
        let bytes = assets.read_archive_path(path).expect("vulture texture");
        let dds = openfnv_formats_dds::Dds::from_bytes(bytes).expect("vulture dds");

        assert!(dds.width() > 0 && dds.height() > 0);
    }
}

#[test]
fn builds_colliders_for_the_saloon_door() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let Some((origin, colliders)) = reference_colliders(&world, &assets, 0x0010_636f) else {
        return;
    };

    assert!(!colliders.is_empty(), "door has no collision");
    assert!(
        colliders
            .iter()
            .all(|collider| collider.owner == openfnv_core::FormId::from_raw(0x0010_636f))
    );

    let near = colliders.iter().any(|collider| {
        collider_vertices(collider).iter().any(|vertex| {
            (vertex[0] - origin.x).powi(2)
                + (vertex[1] - origin.y).powi(2)
                + (vertex[2] - origin.z).powi(2)
                < 200.0f32.powi(2)
        })
    });

    assert!(near, "door collider is not at the door");
}

#[test]
fn includes_the_persistent_store_door_collision() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let Some((_origin, door_colliders)) = reference_colliders(&world, &assets, 0x0010_6373) else {
        return;
    };
    let colliders = crate::static_colliders_around(&world, cell, default_radius(), &assets);

    assert!(
        door_colliders
            .iter()
            .all(|door| collider_is_included(door, &colliders)),
        "persistent store door collider missing from the window"
    );
}

#[test]
fn renders_persistent_references_with_enable_state() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let scene = goodsprings_scene(&world, &assets);

    for raw in [0x0010_636f, 0x0013_005f] {
        let expected = reference_meshes(&world, &assets, raw).expect("enabled reference model");

        assert!(
            scene_contains(&scene, &expected),
            "enabled persistent reference {raw:#x} missing from scene"
        );
    }

    for raw in [0x0015_efb7, 0x0010_6b09] {
        let expected = reference_meshes(&world, &assets, raw).expect("disabled reference model");

        assert!(
            !scene_contains(&scene, &expected),
            "disabled reference {raw:#x} rendered"
        );
    }
}

#[test]
fn includes_enabled_persistent_colliders_and_skips_disabled() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let colliders = crate::static_colliders_around(&world, cell, default_radius(), &assets);

    for raw in [0x0010_636f, 0x0013_005f] {
        let (_, expected) =
            reference_colliders(&world, &assets, raw).expect("enabled reference colliders");

        assert!(!expected.is_empty(), "{raw:#x} has no colliders");
        assert!(
            expected
                .iter()
                .all(|collider| collider_is_included(collider, &colliders)),
            "enabled persistent reference {raw:#x} missing from collision"
        );
    }

    for raw in [0x0015_efb7, 0x0010_6b09] {
        let Some((_, expected)) = reference_colliders(&world, &assets, raw) else {
            continue;
        };

        assert!(!expected.is_empty(), "{raw:#x} has no colliders");
        assert!(
            !expected
                .iter()
                .all(|collider| collider_is_included(collider, &colliders)),
            "disabled reference {raw:#x} in collision"
        );
    }
}

#[test]
fn builds_static_colliders_for_goodsprings() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let colliders = crate::static_colliders(&world, cell, &assets);

    assert!(colliders.len() > 100, "{}", colliders.len());
    assert!(colliders.iter().any(|collider| matches!(
        &collider.shape,
        crate::ColliderShape::Trimesh { indices, .. } if !indices.is_empty()
    )));

    let around = crate::static_colliders_around(&world, cell, default_radius(), &assets);

    assert!(around.len() > colliders.len(), "{}", around.len());
    assert!(around.len() > 400, "{}", around.len());
}

#[test]
fn prepares_a_scene_off_thread() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let mut service = crate::scene::worker::SceneService::new(Arc::new(world), Arc::new(assets));
    let cell = openfnv_core::FormId::from_raw(GOODSPRINGS);
    service.request(cell, default_radius());

    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        if let Some(response) = service.poll() {
            let (response_cell, generation, scene) = response.into_parts();

            assert_eq!(response_cell, cell);
            assert_eq!(generation, service.generation());

            let scene = scene.expect("prepared scene");
            assert!(!scene.meshes.is_empty(), "no prepared meshes");

            return;
        }

        assert!(Instant::now() < deadline, "scene worker timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
}
