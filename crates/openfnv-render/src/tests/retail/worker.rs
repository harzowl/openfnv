//! Background scene worker test against retail data.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{GOODSPRINGS, default_radius, goodsprings_world};
use crate::scene::worker::PreparedMaterial;

#[test]
fn prepares_a_scene_off_thread() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let mut service = crate::scene::worker::SceneService::builder()
        .world(Arc::new(std::sync::RwLock::new(world)))
        .assets(Arc::new(assets))
        .models(Arc::new(openfnv_models::ModelCache::default()))
        .build()
        .expect("scene worker");
    let cell = openfnv_core::FormId::from_raw(GOODSPRINGS);
    service.request(cell, default_radius());

    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        if let Some(response) = service.poll() {
            assert_eq!(response.cell, cell);
            assert_eq!(response.generation(), service.generation());

            let window = response.into_result().expect("prepared scene");
            assert!(!window.chunks.is_empty(), "no prepared chunks");
            assert!(
                window.chunks.iter().any(|chunk| !chunk.meshes.is_empty()),
                "no prepared meshes"
            );

            assert_prepared_terrain(&window);

            return;
        }

        assert!(Instant::now() < deadline, "scene worker timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Checks prepared terrain materials reference valid decoded images.
fn assert_prepared_terrain(window: &crate::scene::worker::SceneWindow) {
    let mut blended = false;

    for chunk in &window.chunks {
        for mesh in &chunk.meshes {
            let PreparedMaterial::Terrain { layers } = &mesh.material else {
                continue;
            };

            assert!(!layers.is_empty());

            for index in layers.iter().flatten() {
                assert!(*index < chunk.images.len());
            }

            blended |= layers.len() > 1;
        }
    }

    assert!(blended, "no prepared terrain quadrant blended layers");
}
