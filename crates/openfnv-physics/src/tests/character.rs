//! Collider placement tests for the physics world.

use super::flat_heights;
use crate::PhysicsWorld;

#[test]
fn collision_shapes_stay_centered_on_their_bodies() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -800.0]);
    let terrain = world.add_terrain(-18, 0, &flat_heights());

    let position = world.body_position(terrain).expect("terrain body");

    assert!((position[0] + 71_680.0).abs() < 0.01, "{position:?}");
    assert!((position[1] - 2048.0).abs() < 0.01, "{position:?}");
    assert!(position[2].abs() < 0.01, "{position:?}");
}
