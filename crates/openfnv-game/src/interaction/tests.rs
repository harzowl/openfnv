//! Interaction crosshair and container-panel tests.

use openfnv_formats::FormId;

use super::*;
use crate::containers::InventoryKind;

fn container(items: Vec<InventoryItem>) -> ContainerEntity {
    ContainerEntity {
        reference: FormId::from_raw(1),
        label: "Mailbox".to_string(),
        items,
        looted: false,
    }
}

fn item(label: &str, count: i32) -> InventoryItem {
    InventoryItem {
        item: FormId::from_raw(2),
        label: label.to_string(),
        count,
        kind: InventoryKind::Other,
        weight: 0.0,
        instance: None,
        weapon: None,
    }
}

#[test]
fn empty_container_shows_the_empty_marker() {
    assert_eq!(
        container_lines(&container(Vec::new())),
        vec!["Mailbox".to_string(), "[Empty]".to_string()]
    );
}

#[test]
fn container_lists_each_stack() {
    let lines = container_lines(&container(vec![
        item("Bottle Cap", 12),
        item("Pre-war Money", 2),
    ]));

    assert_eq!(
        lines,
        vec![
            "Mailbox".to_string(),
            "Bottle Cap x12".to_string(),
            "Pre-war Money x2".to_string(),
        ]
    );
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
