//! Physics clock, filter and world tests.
use openfnv_core::{
    Acceleration, Direction, Extents, GameUnits, GameUnitsPerSecond, PlanarDirection, Position,
    Seconds, Triangle,
};

use openfnv_data::HeightGrid;

use crate::{
    BodyHandle, Character, CharacterConfig, CollisionFilter, GroupFilter, PhysicsClock,
    PhysicsWorld,
};

mod character;
mod query;

fn filter(raw: u32) -> CollisionFilter {
    CollisionFilter::from_raw(raw)
}

fn settle(world: &mut PhysicsWorld, body: BodyHandle) -> Position {
    for _ in 0..300 {
        world.step(Seconds::new(1.0 / 60.0));
    }

    world.body_position(body).expect("body")
}

#[test]
fn advances_one_step_at_sixty_hertz() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(Seconds::new(1.0 / 60.0));

    assert_eq!(plan.steps.value(), 1);
    assert!((plan.quantum.value() - 1.0 / 60.0).abs() < 1e-6);
    assert!(clock.accumulator().value() < 1e-5);
}

#[test]
fn accumulates_two_steps() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(Seconds::new(2.0 / 60.0));

    assert_eq!(plan.steps.value(), 2);
    assert!(clock.accumulator().value() < 1e-5);
}

#[test]
fn clamps_and_caps_ordinary_steps_at_three() {
    let mut clock = PhysicsClock::new();
    let plan = clock.advance(Seconds::new(1.0));

    assert_eq!(plan.steps.value(), 3);
    assert!(clock.accumulator().value() > 0.0);
    assert!(clock.accumulator().value() < 0.166_67);
}

#[test]
fn quick_sim_caps_at_one_step() {
    let mut clock = PhysicsClock::new();
    clock.set_quick_sim(true);

    let plan = clock.advance(Seconds::new(1.0));

    assert_eq!(plan.steps.value(), 1);
}

#[test]
fn time_scale_changes_the_quantum_and_count() {
    let mut clock = PhysicsClock::new();
    clock.set_time_scale(0.5);

    let plan = clock.advance(Seconds::new(1.0 / 60.0));

    assert_eq!(plan.steps.value(), 2);
    assert!((plan.quantum.value() - 1.0 / 120.0).abs() < 1e-6);
}

#[test]
fn ignores_invalid_deltas() {
    let mut clock = PhysicsClock::new();

    assert_eq!(clock.advance(Seconds::new(-1.0)).steps.value(), 0);
    assert_eq!(clock.advance(Seconds::new(f32::NAN)).steps.value(), 0);
    assert_eq!(clock.advance(Seconds::new(f32::INFINITY)).steps.value(), 0);
    assert_eq!(clock.accumulator().value(), 0.0);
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
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -9.81));
    world.add_static_box(Position::from_xz(0.0, 0.0), Extents::new(10.0, 10.0, 0.5));

    let body = world.add_dynamic_box(
        Position::from_xz(0.0, 3.0),
        Extents::new(0.5, 0.5, 0.5),
        1.0,
    );
    let position = settle(&mut world, body);

    assert_eq!(world.body_count(), 2);
    assert!((position.z - 1.0).abs() < 0.1, "{position:?}");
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
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -9.81));

    let _ = world.add_terrain(0, 0, &flat_heights());

    let body = world.add_dynamic_box(
        Position::new(100.0, 100.0, 5.0),
        Extents::new(0.5, 0.5, 0.5),
        1.0,
    );
    let position = settle(&mut world, body);

    assert!((position.z - 0.5).abs() < 0.1, "{position:?}");
}

fn character_world() -> (PhysicsWorld, Character) {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));

    world.add_static_box(
        Position::from_xz(0.0, 0.0),
        Extents::new(500.0, 500.0, 16.0),
    );

    let character = world.add_character(Position::from_xz(0.0, 200.0), CharacterConfig::default());

    (world, character)
}

fn step_character(world: &mut PhysicsWorld, character: &mut Character, direction: PlanarDirection) {
    world.move_character(character, direction, false, 1.0, Seconds::new(1.0 / 60.0));
    world.step(Seconds::new(1.0 / 60.0));
}

fn settle_character(world: &mut PhysicsWorld, character: &mut Character) {
    for _ in 0..180 {
        step_character(world, character, PlanarDirection::new(0.0, 0.0));
    }
}

fn assert_static_height(world: &mut PhysicsWorld) {
    let mut character =
        world.add_character(Position::from_xz(0.0, 200.0), CharacterConfig::default());

    settle_character(world, &mut character);

    let z = world.character_position(&character).expect("character").z;

    assert!((z - 76.1).abs() < 2.0, "{z}");
}

#[test]
fn character_lands_on_flat_ground() {
    let (mut world, mut character) = character_world();

    settle_character(&mut world, &mut character);

    let state = world.move_character(
        &mut character,
        PlanarDirection::new(0.0, 0.0),
        false,
        1.0,
        Seconds::new(1.0 / 60.0),
    );

    let config = CharacterConfig::default();
    let expected = 16.0 + config.center_height() + config.contact_skin;

    assert!(state.grounded);
    assert!(
        (state.position.z - expected).abs() < 1.0,
        "{:?}",
        state.position
    );
    assert_eq!(world.character_position(&character), Some(state.position));
}

#[test]
fn character_lands_on_a_convex_hull() {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let hull = [
        Position::from_xy(-50.0, -50.0),
        Position::from_xy(50.0, -50.0),
        Position::from_xy(50.0, 50.0),
        Position::from_xy(-50.0, 50.0),
        Position::new(-50.0, -50.0, 10.0),
        Position::new(50.0, -50.0, 10.0),
        Position::new(50.0, 50.0, 10.0),
        Position::new(-50.0, 50.0, 10.0),
    ];

    assert!(world.add_static_convex_hull(&hull).is_some());

    assert_static_height(&mut world);
}

fn trimesh_world(vertices: &[Position]) -> PhysicsWorld {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let triangles = [Triangle::new(0, 1, 2), Triangle::new(0, 2, 3)];

    assert!(world.add_static_trimesh(vertices, &triangles).is_some());

    world
}

#[test]
fn character_lands_on_a_trimesh() {
    let mut world = trimesh_world(&[
        Position::new(-50.0, -50.0, 10.0),
        Position::new(50.0, -50.0, 10.0),
        Position::new(50.0, 50.0, 10.0),
        Position::new(-50.0, 50.0, 10.0),
    ]);

    assert_static_height(&mut world);
}

#[test]
fn character_walks_and_jumps() {
    let (mut world, mut character) = character_world();

    settle_character(&mut world, &mut character);

    let start = world.character_position(&character).expect("character");

    for _ in 0..60 {
        step_character(&mut world, &mut character, PlanarDirection::new(0.0, 1.0));
    }

    let walked = world.character_position(&character).expect("character");

    assert!((walked.y - start.y - 308.0).abs() < 20.0, "{walked:?}");

    world.move_character(
        &mut character,
        PlanarDirection::new(0.0, 0.0),
        true,
        1.0,
        Seconds::new(1.0 / 60.0),
    );
    world.step(Seconds::new(1.0 / 60.0));

    let mut peak = world.character_position(&character).expect("character").z;

    for _ in 0..40 {
        step_character(&mut world, &mut character, PlanarDirection::new(0.0, 0.0));
        peak = peak.max(world.character_position(&character).expect("character").z);
    }

    assert!(peak > walked.z + 10.0, "{peak} vs {walked:?}");

    settle_character(&mut world, &mut character);

    let landed = world.character_position(&character).expect("character");
    let config = CharacterConfig::default();
    let expected = 16.0 + config.center_height() + config.contact_skin;

    assert!((landed.z - expected).abs() < 1.0, "{landed:?}");
}

#[test]
fn ray_ignores_the_character_and_hits_static_geometry() {
    let (mut world, character) = character_world();

    world.step(Seconds::new(1.0 / 60.0));

    assert!(!world.ray_intersects(
        Position::from_xz(0.0, 200.0),
        Direction::z_axis(),
        &character
    ));
    assert!(world.ray_intersects(
        Position::from_xz(0.0, 200.0),
        Direction::from_xz(0.0, -1.0),
        &character
    ));
}

#[test]
fn teleports_a_character() {
    let (mut world, mut character) = character_world();

    world.teleport_character(&mut character, Position::new(10.0, 20.0, 30.0));

    assert_eq!(
        world.character_position(&character),
        Some(Position::new(10.0, 20.0, 30.0))
    );
}

#[test]
fn walks_on_goodsprings_terrain_when_available() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let set = openfnv_formats_esm::PluginSet::open([path]).expect("open FalloutNV.esm");
    let mut world = openfnv_world::World::new();

    openfnv_loader::LoadStats::load_set(&set, &mut world).expect("load plugin set");

    let cell = world
        .cell_by_id(openfnv_core::FormId::from_raw(0x000d_aebb))
        .expect("Goodsprings cell");
    let landscape = world.landscape(cell).expect("landscape");
    let grid = world.cell(cell).and_then(|cell| cell.grid()).expect("grid");
    let heights = landscape.heights.as_ref().expect("heights");
    let spawn = world.entry_spawn(cell).expect("spawn");
    let mut physics = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));

    let _ = physics.add_terrain(grid.x, grid.y, heights);

    let mut character = physics.add_character(
        Position::new(
            spawn.transform.position.x,
            spawn.transform.position.y,
            spawn.transform.position.z + 100.0,
        ),
        CharacterConfig::default(),
    );

    settle_character(&mut physics, &mut character);

    let landed = physics.character_position(&character).expect("landed");

    assert!(landed.z > spawn.transform.position.z, "{landed:?}");

    for _ in 0..60 {
        step_character(&mut physics, &mut character, PlanarDirection::new(0.0, 1.0));
    }

    let walked = physics.character_position(&character).expect("walked");

    assert!(walked.y > landed.y + 50.0, "{walked:?} vs {landed:?}");
}

fn slope_world() -> (PhysicsWorld, Character) {
    let mut world = trimesh_world(&[
        Position::new(-1000.0, -1000.0, 200.0),
        Position::new(1000.0, -1000.0, 200.0),
        Position::new(1000.0, 1000.0, -200.0),
        Position::new(-1000.0, 1000.0, -200.0),
    ]);
    let character = world.add_character(
        Position::new(0.0, -400.0, 280.0),
        CharacterConfig::default(),
    );

    (world, character)
}

#[test]
fn character_walks_down_a_slope_and_jumps() {
    let (mut world, mut character) = slope_world();

    settle_character(&mut world, &mut character);

    for _ in 0..60 {
        let state = world.move_character(
            &mut character,
            PlanarDirection::new(0.0, 1.0),
            false,
            1.0,
            Seconds::new(1.0 / 60.0),
        );
        world.step(Seconds::new(1.0 / 60.0));

        assert!(state.grounded, "{:?}", state.position);
    }

    let ground = world.character_position(&character).expect("ground").z;
    let jumped = world.move_character(
        &mut character,
        PlanarDirection::new(0.0, 1.0),
        true,
        1.0,
        Seconds::new(1.0 / 60.0),
    );

    world.step(Seconds::new(1.0 / 60.0));

    assert!(jumped.vertical_velocity > 0.0, "{jumped:?}");

    let mut peak = world.character_position(&character).expect("jump").z;

    for _ in 0..20 {
        step_character(&mut world, &mut character, PlanarDirection::new(0.0, 1.0));
        peak = peak.max(world.character_position(&character).expect("peak").z);
    }

    assert!(peak > ground + 10.0, "{peak} from {ground}");
}

#[test]
fn jump_speed_uses_gravity_height_and_swimming_multiplier() {
    let config = CharacterConfig::from_half_extents(
        Extents::new(23.0, 17.5, 64.0),
        1.0,
        GameUnitsPerSecond::new(308.0),
        GameUnits::new(64.0),
        2.0,
    );
    let normal = config.jump_speed(false);
    let swimming = config.jump_speed(true);
    let expected = (2.0 * config.gravity.abs() * 64.0).sqrt();

    assert!((normal - expected).abs() < 0.01, "{normal} vs {expected}");
    assert!((swimming - expected * 2.0_f32.sqrt()).abs() < 0.01);

    let scaled = CharacterConfig::from_half_extents(
        Extents::new(23.0, 17.5, 64.0),
        2.0,
        GameUnitsPerSecond::new(308.0),
        GameUnits::new(64.0),
        2.0,
    );
    assert!((scaled.jump_speed(false) - expected * 2.0_f32.sqrt()).abs() < 0.01);
    assert!((scaled.center_height() - 128.0).abs() < 0.001);
    assert!((scaled.radius - 40.5).abs() < 0.001);
    assert!((scaled.step_height - 62.0).abs() < 0.001);
}
