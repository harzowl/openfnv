//! Interaction, container and inventory tests.

use super::*;

fn item(id: u32, count: i32) -> InventoryItem {
    InventoryItem {
        item: FormId::from_raw(id),
        label: format!("item-{id}"),
        count,
        kind: InventoryKind::Other,
    }
}

fn saved() -> (ContainerResetState, FormId) {
    let id = FormId::from_raw(7);
    let mut reset = ContainerResetState::default();
    reset.save(id, Vec::new(), true, 10.0, false);

    (reset, id)
}

#[test]
fn saved_container_expires_after_the_interval() {
    let (mut reset, id) = saved();
    assert!(reset.take(id, 81.9).is_some());

    let (mut reset, id) = saved();
    assert!(reset.take(id, 82.0).is_none());
}

#[test]
fn never_reset_zones_keep_saved_state() {
    let id = FormId::from_raw(9);
    let mut reset = ContainerResetState::default();
    reset.save(id, Vec::new(), true, 10.0, true);

    assert!(reset.take(id, 10_000.0).is_some());
}

#[test]
fn inventory_consumes_one_unit_and_drops_empty_stacks() {
    let mut inventory = PlayerInventory::default();
    inventory.add(item(1, 2));

    inventory.consume_one(FormId::from_raw(1));
    assert_eq!(inventory.nth(0).map(|item| item.count), Some(1));

    inventory.consume_one(FormId::from_raw(1));
    assert!(inventory.nth(0).is_none());
}

#[test]
fn inventory_merges_stacks_and_counts() {
    let mut inventory = PlayerInventory::default();
    inventory.add(item(1, 2));
    inventory.add(item(1, 3));
    inventory.add(item(2, 1));

    assert_eq!(inventory.total(), 6);
    assert_eq!(inventory.stacks().count(), 2);
}

fn physics_with_wall() -> GamePhysics {
    let mut physics = GamePhysics::default();
    physics.add_static_cuboid(Vec3::new(0.0, 0.0, -50.0), Vec3::splat(10.0));
    physics.world.step();

    physics
}

#[test]
fn world_geometry_blocks_a_distant_pick() {
    let physics = physics_with_wall();

    assert!(is_occluded(Vec3::ZERO, Vec3::NEG_Z, 100.0, &physics, None));
}

#[test]
fn the_target_collision_at_the_box_entry_is_not_occlusion() {
    let physics = physics_with_wall();

    assert!(!is_occluded(Vec3::ZERO, Vec3::NEG_Z, 40.0, &physics, None));
}
