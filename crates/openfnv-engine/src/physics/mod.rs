//! The Rapier world and the static colliders built from cell data.
//!
//! Physics runs in Bevy space. Terrain and NIF data are converted once, at the
//! same axis seam as rendering, so collision and rendering cannot drift apart.

mod character;
mod debug;
mod nif;
mod terrain;

use std::collections::HashSet;

use bevy::prelude::*;
pub use rapier3d::prelude::ColliderHandle;
use rapier3d::prelude::{
    Collider, ColliderBuilder, Group, InteractionGroups, InteractionTestMode, PhysicsWorld,
    RigidBodyHandle, Vector,
};

use openfnv_formats::nif::NifCollision;
use openfnv_formats::terrain::Terrain;

use crate::render::DebugToggles;

pub use character::{
    CharacterBody, CharacterCollider, CharacterControllerSettings, CharacterHandles,
    CharacterMovement, move_character,
};
pub use terrain::terrain_collider;

/// Ordered phases of one fixed physics tick.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicsSet {
    /// Character movement resolves against the world from the last step.
    Movement,

    /// Rapier advances the world.
    Step,
}

/// The fixed physics rate used when no [`PhysicsConfig`] is inserted.
pub const DEFAULT_HZ: f32 = 60.0;

/// Startup configuration for the fixed physics step.
#[derive(Debug, Clone, Copy, PartialEq, Resource)]
pub struct PhysicsConfig {
    /// Fixed simulation rate in hertz.
    pub hz: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self { hz: DEFAULT_HZ }
    }
}

impl PhysicsConfig {
    /// Returns the fixed timestep in seconds.
    #[must_use]
    pub fn timestep(self) -> f32 {
        1.0 / self.hz
    }
}

/// The Rapier simulation owned by the engine.
#[derive(Resource)]
pub struct GamePhysics {
    /// The Rapier world stepped in `FixedUpdate`.
    pub world: PhysicsWorld,
}

impl GamePhysics {
    /// Builds a world whose timestep matches the fixed rate.
    #[must_use]
    pub fn new(config: &PhysicsConfig) -> Self {
        let mut world = PhysicsWorld::default();
        world.integration_parameters.dt = config.timestep();

        Self { world }
    }

    /// Inserts one static collider and returns its handle.
    pub fn insert_collider(&mut self, collider: Collider) -> ColliderHandle {
        self.world.colliders.insert(collider)
    }

    /// Adds a static box collider on the world layer.
    ///
    /// This is the placeholder ground and the test world until the cell loader
    /// supplies terrain and NIF collision.
    pub fn add_static_cuboid(&mut self, center: Vec3, half_extents: Vec3) {
        let collider = ColliderBuilder::cuboid(half_extents.x, half_extents.y, half_extents.z)
            .translation(Vector::new(center.x, center.y, center.z))
            .collision_groups(CollisionLayer::World.interaction_groups())
            .build();

        self.insert_collider(collider);
    }

    /// Adds a terrain heightfield centred on the cell.
    ///
    /// `cell_origin` is the cell's south-west corner in game space, matching
    /// the origin rule in ADR 0004. Returns `None` when the cell has no
    /// height data.
    pub fn add_terrain(&mut self, terrain: &Terrain, cell_origin: Vec2) -> Option<ColliderHandle> {
        let collider = terrain_collider(terrain, cell_origin)?;

        Some(self.insert_collider(collider))
    }

    /// Adds the static colliders of a placed NIF.
    ///
    /// `placement` is the NIF reference transform in Bevy space. Colliders are
    /// children of one fixed body per collision body and keep their flattened
    /// part transforms.
    pub fn add_nif_collision(
        &mut self,
        collision: &NifCollision,
        placement: Transform,
    ) -> Vec<ColliderHandle> {
        collision
            .bodies
            .iter()
            .flat_map(|body| nif::insert_body(self, body, placement))
            .collect()
    }

    /// Removes static colliders and any fixed bodies that own them.
    ///
    /// Terrain colliders are standalone; NIF colliders share one fixed body
    /// each. Removing a body also removes its attached colliders, so the
    /// remaining handles are checked before the final pass.
    pub fn remove_colliders(&mut self, handles: &[ColliderHandle]) {
        let bodies: HashSet<RigidBodyHandle> = handles
            .iter()
            .filter_map(|handle| self.world.colliders.get(*handle)?.parent())
            .collect();

        for body in bodies {
            self.world.bodies.remove(
                body,
                &mut self.world.islands,
                &mut self.world.colliders,
                &mut self.world.impulse_joints,
                &mut self.world.multibody_joints,
                &mut self.world.soft_bodies,
                true,
            );
        }

        for handle in handles {
            if self.world.colliders.contains(*handle) {
                self.world.colliders.remove(
                    *handle,
                    &mut self.world.islands,
                    &mut self.world.bodies,
                    &mut self.world.soft_bodies,
                    true,
                );
            }
        }
    }
}

impl Default for GamePhysics {
    fn default() -> Self {
        Self::new(&PhysicsConfig::default())
    }
}

/// Collision groups for the player and the static world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollisionLayer {
    /// Terrain and placed NIF colliders.
    World,

    /// The player capsule, owned by the movement stage.
    Player,
}

impl CollisionLayer {
    /// Returns the Rapier membership group for this layer.
    #[must_use]
    pub const fn membership(self) -> Group {
        match self {
            Self::World => Group::GROUP_1,
            Self::Player => Group::GROUP_2,
        }
    }

    /// Returns the groups this layer interacts with.
    #[must_use]
    pub fn filter(self) -> Group {
        match self {
            Self::World => Group::GROUP_1 | Group::GROUP_2,
            Self::Player => Group::GROUP_1,
        }
    }

    /// Builds the Rapier interaction groups for this layer.
    ///
    /// The world includes the player in its filter so a player collider finds
    /// it through the mutual membership test.
    #[must_use]
    pub fn interaction_groups(self) -> InteractionGroups {
        InteractionGroups::new(self.membership(), self.filter(), InteractionTestMode::And)
    }
}

/// Registers the physics world, the fixed step, and the collider debug view.
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhysicsConfig>()
            .init_resource::<DebugToggles>();

        let config = *app.world().resource::<PhysicsConfig>();
        app.insert_resource(GamePhysics::new(&config))
            .insert_resource(Time::<Fixed>::from_hz(f64::from(config.hz)))
            .configure_sets(FixedUpdate, PhysicsSet::Movement.before(PhysicsSet::Step))
            .add_systems(PreUpdate, apply_physics_config)
            .add_systems(FixedUpdate, step_physics.in_set(PhysicsSet::Step))
            .add_systems(
                Update,
                debug::draw_collider_aabbs.run_if(debug::collider_gizmos_enabled),
            );
    }
}

/// Applies a runtime rate change by rebuilding both clocks.
///
/// The ADR treats a rate change as a restart of the fixed step, not a
/// per-frame adjustment, so the two timestep values are always written
/// together.
fn apply_physics_config(
    config: Res<PhysicsConfig>,
    mut fixed: ResMut<Time<Fixed>>,
    mut physics: ResMut<GamePhysics>,
) {
    if !config.is_changed() {
        return;
    }

    fixed.set_timestep_hz(f64::from(config.hz));
    physics.world.integration_parameters.dt = config.timestep();
}

/// Advances physics once per fixed tick.
///
/// A fixed timestep keeps contacts and the character controller deterministic
/// across frame rates; using the render delta here would make movement depend
/// on the monitor.
fn step_physics(mut physics: ResMut<GamePhysics>) {
    physics.world.step();
}
