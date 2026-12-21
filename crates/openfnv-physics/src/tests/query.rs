//! Ray and sphere sweep query tests.

use openfnv_core::{Acceleration, Direction, Extents, FormId, GameUnits, Position};

use crate::{Character, CharacterConfig, PhysicsWorld, RayHit};

fn wall_world(owner: Option<FormId>) -> (PhysicsWorld, Character) {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let wall = openfnv_test_support::box_hull(
        Position::new(0.0, 150.0, 100.0),
        Extents::new(20.0, 20.0, 20.0),
    );

    let added = match owner {
        Some(form) => world.add_owned_static_convex_hull(form, &wall),
        None => world.add_static_convex_hull(&wall),
    };
    assert!(added.is_some());

    let character = world.add_character(Position::from_xz(0.0, 100.0), CharacterConfig::default());
    world.refresh_queries();

    (world, character)
}

fn cast_forward(world: &PhysicsWorld, origin: Position, character: &Character) -> Option<RayHit> {
    world.ray_hit(
        origin,
        Direction::y_axis(),
        GameUnits::new(300.0),
        character,
    )
}

fn wall_hit(owner: Option<FormId>) -> (PhysicsWorld, Character, RayHit) {
    let (world, character) = wall_world(owner);
    let hit = cast_forward(&world, Position::from_xz(0.0, 100.0), &character).expect("ray hit");

    (world, character, hit)
}

#[test]
fn ray_hit_reports_the_owning_reference_and_distance() {
    let owner = FormId::from_raw(0x800);
    let (_, _, hit) = wall_hit(Some(owner));

    assert_eq!(hit.owner, Some(owner));
    assert!((hit.distance - 130.0).abs() < 0.01, "{hit:?}");
}

#[test]
fn ray_hit_marks_unowned_geometry_and_ignores_the_character() {
    let (world, character, hit) = wall_hit(None);

    assert_eq!(hit.owner, None);
    assert!((hit.distance - 130.0).abs() < 0.01, "{hit:?}");

    let backward = world.ray_hit(
        Position::from_xz(0.0, 100.0),
        Direction::from_xy(0.0, -1.0),
        GameUnits::new(300.0),
        &character,
    );

    assert!(backward.is_none());
}

#[test]
fn sphere_sweep_lists_every_touched_reference_nearest_first() {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let near_owner = FormId::from_raw(0x801);
    let far_owner = FormId::from_raw(0x802);
    let near = openfnv_test_support::box_hull(
        Position::new(0.0, 150.0, 100.0),
        Extents::new(20.0, 20.0, 20.0),
    );
    let far = openfnv_test_support::box_hull(
        Position::new(0.0, 250.0, 100.0),
        Extents::new(20.0, 20.0, 20.0),
    );
    assert!(
        world
            .add_owned_static_convex_hull(near_owner, &near)
            .is_some()
    );
    assert!(
        world
            .add_owned_static_convex_hull(far_owner, &far)
            .is_some()
    );

    let character = world.add_character(Position::from_xz(0.0, 100.0), CharacterConfig::default());
    world.refresh_queries();

    let hits = world.sphere_sweep(
        Position::from_xz(0.0, 100.0),
        Direction::y_axis(),
        GameUnits::new(16.0),
        GameUnits::new(300.0),
        &character,
    );

    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].owner, Some(near_owner));
    assert_eq!(hits[1].owner, Some(far_owner));
    assert!(
        (hits[0].distance.value() - 114.0).abs() < 0.01,
        "{:?}",
        hits[0]
    );
    assert!((hits[0].point.y - 130.0).abs() < 0.01, "{:?}", hits[0]);
    assert!(
        (hits[1].distance.value() - 214.0).abs() < 0.01,
        "{:?}",
        hits[1]
    );
}

#[test]
fn analytic_sphere_and_capsule_react_to_rays() {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let owner = FormId::from_raw(0x803);
    assert!(
        world
            .add_owned_static_sphere(
                owner,
                Position::new(0.0, 100.0, 100.0),
                GameUnits::new(25.0),
            )
            .is_some()
    );
    assert!(
        world
            .add_owned_static_capsule(
                owner,
                Position::new(80.0, 100.0, 80.0),
                Position::new(80.0, 100.0, 120.0),
                GameUnits::new(10.0),
            )
            .is_some()
    );

    let character = world.add_character(Position::from_xz(0.0, 300.0), CharacterConfig::default());
    world.refresh_queries();

    let sphere =
        cast_forward(&world, Position::from_xz(0.0, 100.0), &character).expect("sphere hit");
    assert_eq!(sphere.owner, Some(owner));
    assert!((sphere.distance - 75.0).abs() < 0.01, "{sphere:?}");

    let capsule =
        cast_forward(&world, Position::from_xz(80.0, 100.0), &character).expect("capsule hit");
    assert_eq!(capsule.owner, Some(owner));
    assert!((capsule.distance - 90.0).abs() < 0.01, "{capsule:?}");
}
