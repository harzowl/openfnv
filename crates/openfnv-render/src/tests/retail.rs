//! Retail scene extraction.

use openfnv_assets::AssetSource;
use openfnv_formats_esm::PluginSet;
use openfnv_loader::Loader;
use openfnv_world::{DEFAULT_CELL_RADIUS, World};

use crate::WorldScene;

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

fn goodsprings_world() -> Option<(World, AssetSource, openfnv_world::CellHandle)> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let data_dir = path.parent()?.to_path_buf();
    let set = PluginSet::open([path]).ok()?;
    let mut world = World::new();

    Loader::load_set(&set, &mut world).ok()?;

    let assets = AssetSource::open(&data_dir).ok()?;
    let cell = world.cell_by_id(openfnv_core::FormId::from_raw(GOODSPRINGS))?;

    Some((world, assets, cell))
}

#[test]
fn builds_the_goodsprings_scene_when_available() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let mut scenes = crate::SceneCache::default();
    let scene = WorldScene::build(
        &world,
        openfnv_core::FormId::from_raw(GOODSPRINGS),
        &assets,
        &mut scenes,
    )
    .expect("scene");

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
fn builds_colliders_for_the_saloon_door() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let Some(form) = world.form(openfnv_core::FormId::from_raw(0x0010_aedc)) else {
        return;
    };
    let Some(reference) = world.reference_by_form(form) else {
        return;
    };
    let Some(reference) = world.reference(reference) else {
        return;
    };
    let mut cache = crate::ColliderCache::default();
    let colliders =
        crate::collision::colliders_for_reference(&world, reference, &assets, &mut cache);

    assert!(!colliders.is_empty(), "door has no collision");

    let origin = reference.data().transform.position;
    let near = colliders.iter().any(|collider| {
        let vertices = match collider {
            crate::StaticCollider::Hull { vertices }
            | crate::StaticCollider::Trimesh { vertices, .. } => vertices,
        };

        vertices.iter().any(|vertex| {
            (vertex[0] - origin.x).powi(2)
                + (vertex[1] - origin.y).powi(2)
                + (vertex[2] - origin.z).powi(2)
                < 200.0f32.powi(2)
        })
    });

    assert!(near, "door collider is not at the door");
}

#[test]
fn builds_static_colliders_for_goodsprings() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let colliders = crate::static_colliders(&world, cell, &assets);

    assert!(colliders.len() > 100, "{}", colliders.len());
    assert!(colliders.iter().any(|collider| matches!(
        collider,
        crate::StaticCollider::Trimesh { indices, .. } if !indices.is_empty()
    )));

    let around = crate::static_colliders_around(&world, cell, DEFAULT_CELL_RADIUS, &assets);

    assert!(around.len() > colliders.len(), "{}", around.len());
    assert!(around.len() > 400, "{}", around.len());
}
