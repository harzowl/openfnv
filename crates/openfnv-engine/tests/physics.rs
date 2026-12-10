//! Synthetic tests for the Rapier world, terrain, and NIF static colliders.

#[path = "support/ramp.rs"]
mod ramp;

use bevy::prelude::*;
use openfnv_engine::{
    CollisionLayer, DEFAULT_HZ, GamePhysics, PhysicsConfig, PhysicsPlugin, terrain_collider,
    to_bevy_transform,
};
use openfnv_formats::nif::{
    BlockId, CollisionBody, CollisionFilter, CollisionMotion, CollisionPart, CollisionShape,
    Matrix3, NifCollision, Transform as NifTransform, Triangle, Vector3,
};
use ramp::ramp_terrain;
use rapier3d::prelude::{ColliderHandle, Group, Shape, TypedShape, Vector};

/// The cell origin used by the terrain fixture.
const CELL_ORIGIN: Vec2 = Vec2::new(0.0, 0.0);

/// The cell centre in Bevy space for a cell at the origin.
const CELL_CENTRE: Vec3 = Vec3::new(2048.0, 0.0, -2048.0);

/// One height unit in the `LAND` format, in world units.
const HEIGHT_UNIT: f32 = 8.0;

/// Number of sample intervals along one cell edge.
const GRID_INTERVALS: f32 = 32.0;

/// The top of the synthetic ramp, in world units.
const RAMP_TOP: f32 = GRID_INTERVALS * HEIGHT_UNIT;

/// Floating-point tolerance for converted timesteps.
const TIMESTEP_TOLERANCE: f32 = 1.0e-6;

/// A body-level Havok layer number that passes the static world filter.
const WORLD_LAYER: u32 = 1;

/// Game units per Havok unit for NIF collision dimensions and offsets.
const HAVOK_SCALE: f32 = 7.0;

#[test]
fn terrain_heightfield_matches_the_cell_grid() {
    let terrain = ramp_terrain();
    let collider = terrain_collider(&terrain, CELL_ORIGIN).expect("terrain has a heightfield");

    assert_eq!(
        collider.translation(),
        Vector::new(CELL_CENTRE.x, CELL_CENTRE.y, CELL_CENTRE.z)
    );
    assert_eq!(
        collider.collision_groups().memberships,
        CollisionLayer::World.membership()
    );

    let bounds = collider.compute_aabb();
    assert_eq!(bounds.mins, Vector::new(0.0, 0.0, -4096.0));
    assert_eq!(bounds.maxs, Vector::new(4096.0, RAMP_TOP, 0.0));

    let TypedShape::HeightField(heightfield) = collider.shape().as_typed_shape() else {
        panic!("terrain collider should be a heightfield");
    };
    assert_eq!(heightfield.nrows(), GRID_INTERVALS as usize);
    assert_eq!(heightfield.ncols(), GRID_INTERVALS as usize);
    assert_eq!(heightfield.heights()[(0, 0)], RAMP_TOP);
    assert_eq!(heightfield.heights()[(GRID_INTERVALS as usize, 0)], 0.0);
}

#[test]
fn terrain_collider_follows_the_cell_origin() {
    let terrain = ramp_terrain();
    let origin = Vec2::new(-4096.0, 2048.0);
    let collider = terrain_collider(&terrain, origin).expect("terrain has a heightfield");

    assert_eq!(collider.translation(), Vector::new(-2048.0, 0.0, -4096.0));
}

#[test]
fn nif_collision_builds_one_collider_per_shape() {
    let collision = synthetic_collision();
    let mut physics = GamePhysics::default();

    let handles = physics.add_nif_collision(&collision, Transform::IDENTITY);

    assert_eq!(handles.len(), 8);
    assert_eq!(physics.world.colliders.len(), 8);
    assert_eq!(physics.world.bodies.len(), 7);

    let mut counts = ShapeCounts::default();

    for handle in handles {
        let collider = &physics.world.colliders[handle];
        counts.record(collider.shape());
        assert_eq!(
            collider.collision_groups().memberships,
            CollisionLayer::World.membership()
        );
        assert_eq!(collider.user_data, u128::from(WORLD_LAYER));
    }

    assert_eq!(
        counts,
        ShapeCounts {
            trimesh: 1,
            convex: 1,
            cuboid: 2,
            ball: 2,
            capsule: 1,
            cylinder: 1,
        }
    );
}

#[test]
fn nif_transforms_use_the_render_axis_seam() {
    let mut collision = synthetic_collision();
    collision.bodies.truncate(1);

    let transform = NifTransform {
        translation: Vector3::new(100.0, 200.0, 300.0),
        rotation: Matrix3::IDENTITY,
        scale: 1.0,
    };
    collision.bodies[0].transform = transform;

    let (physics, handles) = add_nif(&collision);
    let collider = &physics.world.colliders[handles[0]];
    let parent = collider.parent().expect("collider belongs to a fixed body");
    let body = &physics.world.bodies[parent];
    let expected = to_bevy_transform(transform).translation * HAVOK_SCALE;

    assert_eq!(
        body.translation(),
        Vector::new(1.0, 3.0, -2.0) * 100.0 * HAVOK_SCALE
    );
    assert_eq!(
        body.translation(),
        Vector::new(expected.x, expected.y, expected.z)
    );
}

#[test]
fn compound_parts_keep_their_local_transforms() {
    let mut collision = synthetic_collision();
    collision.bodies.clear();
    collision
        .bodies
        .push(collision_body(CollisionShape::Compound {
            parts: vec![CollisionPart {
                transform: NifTransform {
                    translation: Vector3::new(1.0, 2.0, 3.0),
                    ..NifTransform::IDENTITY
                },
                shape: CollisionShape::Sphere { radius: 1.0 },
                filter: CollisionFilter::from_raw(WORLD_LAYER),
                material: 0,
            }],
        }));

    let (physics, handles) = add_nif(&collision);
    let collider = &physics.world.colliders[handles[0]];

    assert_eq!(
        collider.translation(),
        Vector::new(1.0, 3.0, -2.0) * HAVOK_SCALE
    );
}

#[test]
fn collision_layers_match_the_player_world_contract() {
    let world = CollisionLayer::World.interaction_groups();
    let player = CollisionLayer::Player.interaction_groups();

    assert_eq!(world.memberships, Group::GROUP_1);
    assert_eq!(world.filter, Group::GROUP_1 | Group::GROUP_2);
    assert_eq!(player.memberships, Group::GROUP_2);
    assert_eq!(player.filter, Group::GROUP_1);
    assert!(world.test(player));
    assert!(player.test(world));
}

#[test]
fn physics_config_defaults_to_sixty_hertz() {
    assert_eq!(PhysicsConfig::default().hz, DEFAULT_HZ);
    assert_eq!(PhysicsConfig::default().timestep(), 1.0 / DEFAULT_HZ);
}

#[test]
fn physics_plugin_applies_and_rebuilds_the_fixed_step() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(PhysicsConfig { hz: 30.0 })
        .add_plugins(PhysicsPlugin);

    app.update();
    assert_timestep(&app, 30.0);

    app.world_mut().resource_mut::<PhysicsConfig>().hz = 120.0;
    app.update();
    assert_timestep(&app, 120.0);
}

#[test]
fn removing_cell_colliders_removes_their_bodies() {
    let collision = synthetic_collision();
    let mut physics = GamePhysics::default();
    let handles = physics.add_nif_collision(&collision, Transform::IDENTITY);

    assert!(!handles.is_empty());
    assert!(physics.world.bodies.iter().count() > 0);

    physics.remove_colliders(&handles);

    assert_eq!(physics.world.colliders.iter().count(), 0);
    assert_eq!(physics.world.bodies.iter().count(), 0);
}

/// Adds a synthetic collision at the identity placement.
fn add_nif(collision: &NifCollision) -> (GamePhysics, Vec<ColliderHandle>) {
    let mut physics = GamePhysics::default();
    let handles = physics.add_nif_collision(collision, Transform::IDENTITY);

    (physics, handles)
}

/// Checks the fixed clock and Rapier timestep agree.
fn assert_timestep(app: &App, hz: f32) {
    let fixed = app
        .world()
        .resource::<Time<Fixed>>()
        .timestep()
        .as_secs_f32();
    let physics = app.world().resource::<GamePhysics>();
    let expected = 1.0 / hz;

    assert!((fixed - expected).abs() < TIMESTEP_TOLERANCE);
    assert!((physics.world.integration_parameters.dt - expected).abs() < TIMESTEP_TOLERANCE);
}

/// Counts the Rapier shape kinds produced by a conversion.
#[derive(Debug, Default, PartialEq, Eq)]
struct ShapeCounts {
    /// Triangle meshes.
    trimesh: usize,

    /// Convex polyhedra.
    convex: usize,

    /// Boxes.
    cuboid: usize,

    /// Spheres.
    ball: usize,

    /// Capsules.
    capsule: usize,

    /// Cylinders.
    cylinder: usize,
}

impl ShapeCounts {
    /// Records one shape.
    fn record(&mut self, shape: &dyn Shape) {
        match shape.as_typed_shape() {
            TypedShape::TriMesh(_) => self.trimesh += 1,
            TypedShape::ConvexPolyhedron(_) => self.convex += 1,
            TypedShape::Cuboid(_) => self.cuboid += 1,
            TypedShape::Ball(_) => self.ball += 1,
            TypedShape::Capsule(_) => self.capsule += 1,
            TypedShape::Cylinder(_) => self.cylinder += 1,
            _ => {}
        }
    }
}

/// Builds one synthetic collision body.
fn collision_body(shape: CollisionShape) -> CollisionBody {
    CollisionBody {
        collision_object: BlockId::from_raw(1),
        body: BlockId::from_raw(2),
        target: None,
        transform: NifTransform::IDENTITY,
        shape,
        filter: CollisionFilter::from_raw(WORLD_LAYER),
        motion: CollisionMotion::Fixed,
        mass: 0.0,
        friction: 0.5,
        restitution: 0.0,
    }
}

/// Builds a collision with every supported static shape.
fn synthetic_collision() -> NifCollision {
    let part_filter = CollisionFilter::from_raw(WORLD_LAYER);
    let compound = CollisionShape::Compound {
        parts: vec![
            CollisionPart {
                transform: NifTransform::IDENTITY,
                shape: CollisionShape::Cuboid {
                    half_extents: Vector3::new(1.0, 1.0, 1.0),
                },
                filter: part_filter,
                material: 0,
            },
            CollisionPart {
                transform: NifTransform::IDENTITY,
                shape: CollisionShape::Sphere { radius: 1.0 },
                filter: part_filter,
                material: 0,
            },
        ],
    };
    let bodies = vec![
        collision_body(trimesh()),
        collision_body(convex_hull()),
        collision_body(CollisionShape::Cuboid {
            half_extents: Vector3::new(1.0, 2.0, 3.0),
        }),
        collision_body(CollisionShape::Sphere { radius: 2.0 }),
        collision_body(CollisionShape::Capsule {
            first: Vector3::new(0.0, 0.0, -1.0),
            second: Vector3::new(0.0, 0.0, 1.0),
            radius: 0.5,
        }),
        collision_body(CollisionShape::Cylinder {
            first: Vector3::new(0.0, 0.0, -2.0),
            second: Vector3::new(0.0, 0.0, 2.0),
            radius: 0.75,
        }),
        collision_body(compound),
    ];

    NifCollision {
        bodies,
        warnings: Vec::new(),
    }
}

/// Builds a single-triangle trimesh.
fn trimesh() -> CollisionShape {
    CollisionShape::Trimesh {
        vertices: vec![
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
        ],
        triangles: vec![Triangle { a: 0, b: 1, c: 2 }],
    }
}

/// Builds a tetrahedron convex hull.
fn convex_hull() -> CollisionShape {
    CollisionShape::ConvexHull {
        vertices: vec![
            Vector3::new(1.0, 1.0, 1.0),
            Vector3::new(1.0, -1.0, -1.0),
            Vector3::new(-1.0, 1.0, -1.0),
            Vector3::new(-1.0, -1.0, 1.0),
        ],
    }
}
