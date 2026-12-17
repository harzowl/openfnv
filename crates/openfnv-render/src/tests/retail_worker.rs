//! Background scene worker test against retail data.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::retail::{GOODSPRINGS, default_radius, goodsprings_world};

#[test]
fn prepares_a_scene_off_thread() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let mut service = crate::scene::worker::SceneService::new(Arc::new(world), Arc::new(assets))
        .expect("scene worker");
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
