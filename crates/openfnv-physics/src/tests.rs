//! Physics clock, filter and world tests.

use openfnv_data::HeightGrid;

use crate::{BodyHandle, CollisionFilter, GroupFilter, PhysicsClock, PhysicsWorld};

fn filter(raw: u32) -> CollisionFilter {
    CollisionFilter::from_raw(raw)
}

fn settle(world: &mut PhysicsWorld, body: BodyHandle) -> [f32; 3] {
    for _ in 0..300 {
        world.step(1.0 / 60.0);
    }

    world.body_position(body).expect("body")
}

#[test]
fn advances_one_step_at_sixty_hertz() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(1.0 / 60.0);

    assert_eq!(plan.steps, 1);
    assert!((plan.quantum - 1.0 / 60.0).abs() < 1e-6);
    assert!(clock.accumulator() < 1e-5);
}

#[test]
fn accumulates_two_steps() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(2.0 / 60.0);

    assert_eq!(plan.steps, 2);
    assert!(clock.accumulator() < 1e-5);
}

#[test]
fn clamps_and_caps_ordinary_steps_at_three() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(1.0);

    assert_eq!(plan.steps, 3);
    assert!(clock.accumulator() > 0.0);
    assert!(clock.accumulator() < 0.166_67);
}

#[test]
fn quick_sim_caps_at_one_step() {
    let mut clock = PhysicsClock::new();
    clock.set_quick_sim(true);

    let plan = clock.advance(1.0);

    assert_eq!(plan.steps, 1);
}

#[test]
fn time_scale_changes_the_quantum_and_count() {
    let mut clock = PhysicsClock::new();
    clock.set_time_scale(0.5);

    let plan = clock.advance(1.0 / 60.0);

    assert_eq!(plan.steps, 2);
    assert!((plan.quantum - 1.0 / 120.0).abs() < 1e-6);
}

#[test]
fn ignores_invalid_deltas() {
    let mut clock = PhysicsClock::new();

    assert_eq!(clock.advance(-1.0).steps, 0);
    assert_eq!(clock.advance(f32::NAN).steps, 0);
    assert_eq!(clock.advance(f32::INFINITY).steps, 0);
    assert_eq!(clock.accumulator(), 0.0);
}

#[test]
fn packs_layer_part_and_group() {
    let value = filter((0x1234 << 16) | (5 << 8) | 0x42);

    assert_eq!(value.group(), 0x1234);
    assert_eq!(value.part(), 5);
    assert_eq!(value.layer(), 0x42);
}

#[test]
fn default_filter_uses_the_layer_table() {
    let table = GroupFilter::new();

    assert!(table.collides(filter(0x0001_0000), filter(0x0002_0000)));
    assert!(table.collides(filter(0x0000), filter(0x0000)));
}

#[test]
fn same_group_with_matching_subparts_does_not_collide() {
    let table = GroupFilter::new();

    assert!(!table.collides(filter(0x0001_0400), filter(0x0001_0000)));
    assert!(!table.collides(filter(0x0001_0000), filter(0x0001_0400)));
}

#[test]
fn same_group_with_a_subpart_difference_collides() {
    let table = GroupFilter::new();

    assert!(table.collides(filter(0x0001_0820), filter(0x0001_0080)));
}

#[test]
fn disabled_layer_pairs_stop_colliding() {
    let mut table = GroupFilter::new();
    table.disable_pair(0, 0);

    assert!(!table.collides(filter(0), filter(0)));
    assert!(table.collides(filter(1), filter(1)));
}

#[test]
fn bitfields_reenable_layer_pairs() {
    let mut table = GroupFilter::new();
    table.disable_pair(1, 2);
    assert!(!table.collides(filter(1), filter(2)));

    table.enable_bitfield(1 << 1, 1 << 2);
    assert!(table.collides(filter(1), filter(2)));
}

#[test]
fn drops_a_box_onto_the_floor() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -9.81]);
    world.add_static_box([0.0, 0.0, 0.0], [10.0, 10.0, 0.5]);

    let body = world.add_dynamic_box([0.0, 0.0, 3.0], [0.5, 0.5, 0.5], 1.0);
    let position = settle(&mut world, body);

    assert_eq!(world.body_count(), 2);
    assert!((position[2] - 1.0).abs() < 0.1, "{position:?}");
}

fn flat_heights() -> HeightGrid {
    let mut payload = Vec::with_capacity(1096);

    payload.extend_from_slice(&0.0f32.to_le_bytes());
    payload.extend_from_slice(&[0u8; 1089]);
    payload.extend_from_slice(&[0, 0, 0]);

    HeightGrid::decode(&payload).expect("heights")
}

#[test]
fn drops_a_box_onto_terrain() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -9.81]);

    let _ = world.add_terrain(0, 0, &flat_heights());

    let body = world.add_dynamic_box([100.0, 100.0, 5.0], [0.5, 0.5, 0.5], 1.0);
    let position = settle(&mut world, body);

    assert!((position[2] - 0.5).abs() < 0.1, "{position:?}");
}
