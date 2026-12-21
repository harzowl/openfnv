//! Character capsule state and tuning.

pub(crate) mod contact;
pub(crate) mod motion;
pub(crate) mod triangle;

use openfnv_core::{Direction, Extents, GameUnits, GameUnitsPerSecond, Position};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::world::{PhysicsWorld, from_rapier_point, to_rapier_direction, to_rapier_point};

/// Game units per Havok unit in the retail executable.
const HAVOK_UNIT: f32 = 6.999_125_7;

/// World gravity magnitude in game units per second squared.
///
/// The retail Havok world runs at 98.1 Havok units a second squared.
const GRAVITY: f32 = 98.1 * HAVOK_UNIT;

/// Cosine of the steepest walkable slope, 47 degrees.
const MAX_SLOPE_COSINE: f32 = 0.681_998_4;

/// Fallback humanoid half extents when the player skeleton has no `BSBound`.
///
/// These are the engine's built-in stand-in extents before actor scale.
const DEFAULT_HALF_EXTENTS: Extents = Extents::new(23.0, 17.5, 64.0);

/// Retail eye level above the feet before actor scale.
const EYE_LEVEL: f32 = 120.0;

/// Retail step height before actor scale.
const STEP_HEIGHT: f32 = 31.0;

/// Character tuning in game units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterConfig {
    /// Capsule radius.
    pub radius: f32,

    /// Half height of the capsule's cylinder section.
    pub half_height: f32,

    /// Eye offset above the capsule centre.
    pub eye_height: f32,

    /// Ground speed in game units per second.
    pub move_speed: f32,

    /// Jump height before the swimming multiplier, in game units.
    pub jump_height: f32,

    /// Multiplier applied to jump height while swimming.
    pub jump_swimming_multiplier: f32,

    /// Downward acceleration in game units per second squared; expected negative.
    pub gravity: f32,

    /// Maximum climbable step height in game units.
    pub step_height: f32,

    /// Cosine of the steepest walkable slope.
    pub slope_cosine: f32,

    /// Gap kept between the capsule surface and the world, in game units.
    pub contact_skin: f32,

    /// Extra reach for nearby resting contacts, in game units.
    pub contact_margin: f32,

    /// Maximum ground snap distance in game units.
    // TODO(#134): refine the snap probe against the retail controller.
    pub ground_snap_distance: f32,
}

impl CharacterConfig {
    /// Builds humanoid tuning from a skeleton box's half extents and actor scale.
    ///
    /// The capsule radius is half the sum of the horizontal extents, the
    /// total height is twice the vertical extent, and the eye sits at the
    /// retail eye level scaled by the actor. The vertical extent is also the
    /// capsule centre's height above the feet once the radius is part of the
    /// shape.
    #[must_use]
    pub fn from_half_extents(
        half_extents: Extents,
        scale: f32,
        move_speed: GameUnitsPerSecond,
        jump_height: GameUnits,
        jump_swimming_multiplier: f32,
    ) -> Self {
        let move_speed = move_speed.value();
        let jump_height = jump_height.value();
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let extent_x = half_extents.x.abs() * scale;
        let extent_y = half_extents.y.abs() * scale;
        let extent_z = half_extents.z.abs() * scale;
        let radius = (extent_x + extent_y) * 0.5;
        let center_height = extent_z.max(radius);

        Self {
            radius,
            half_height: (center_height - radius).max(0.0),
            eye_height: EYE_LEVEL * scale - center_height,
            move_speed,
            jump_height: jump_height * scale,
            jump_swimming_multiplier,
            gravity: -GRAVITY,
            step_height: STEP_HEIGHT * scale,
            slope_cosine: MAX_SLOPE_COSINE,
            contact_skin: 0.05 * HAVOK_UNIT,
            contact_margin: 0.15 * HAVOK_UNIT,
            ground_snap_distance: STEP_HEIGHT * scale * 0.5,
        }
    }

    /// Returns the engine's fallback humanoid half extents.
    #[must_use]
    pub const fn fallback_half_extents() -> Extents {
        DEFAULT_HALF_EXTENTS
    }

    /// Returns the capsule centre above the actor's feet.
    #[must_use]
    pub const fn center_height(&self) -> f32 {
        self.half_height + self.radius
    }

    /// Returns the actor's full height in game units.
    #[must_use]
    pub const fn actor_height(&self) -> f32 {
        self.center_height() * 2.0
    }

    /// Returns the upward speed for a jump, with the swimming multiplier.
    #[must_use]
    pub fn jump_speed(&self, swimming: bool) -> f32 {
        let height = if swimming {
            self.jump_height * self.jump_swimming_multiplier
        } else {
            self.jump_height
        };

        (2.0 * self.gravity.abs() * height.abs()).sqrt()
    }
}

impl Default for CharacterConfig {
    fn default() -> Self {
        // FalloutNV.esm GMST values with the engine's built-in skeleton
        // fallback bound, before any loaded world settings or skeleton data.
        Self::from_half_extents(
            DEFAULT_HALF_EXTENTS,
            1.0,
            GameUnitsPerSecond::new(308.0),
            GameUnits::new(64.0),
            2.0,
        )
    }
}

/// A kinematic character capsule.
///
/// Holds the Rapier body and movement tuning; move it through [`PhysicsWorld`]
/// so the body and the cached state stay in step.
pub struct Character {
    /// Rapier body owned by this controller.
    pub(crate) body: RigidBodyHandle,

    /// Capsule collider attached to `body`.
    pub(crate) collider: ColliderHandle,

    /// Capsule dimensions reused for movement and collider builds.
    pub(crate) shape: Capsule,

    /// Tuning values.
    pub(crate) config: CharacterConfig,

    /// Current upward velocity.
    pub(crate) vertical_velocity: f32,

    /// Whether the last move touched the ground.
    pub(crate) grounded: bool,

    /// Whether the actor is in the controller's swimming state.
    pub(crate) swimming: bool,
}

/// The result of one character move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterState {
    /// Capsule centre in game coordinates.
    pub position: Position,

    /// Whether the character touched the ground.
    pub grounded: bool,

    /// Current upward velocity.
    pub vertical_velocity: f32,
}

/// One collider returned by a shape cast together with its impact data.
pub(crate) struct ColliderCastHit {
    /// Collider that stopped the cast.
    pub(crate) handle: ColliderHandle,

    /// Rapier impact geometry and time of impact for that collider.
    pub(crate) hit: ShapeCastHit,
}

/// Builds the query filter that skips the character capsule and sensors.
pub(crate) fn character_query_filter(character: &Character) -> QueryFilter<'static> {
    QueryFilter::default()
        .exclude_collider(character.collider)
        .exclude_rigid_body(character.body)
        .exclude_sensors()
}

impl Character {
    /// Returns the eye offset above the capsule centre.
    #[must_use]
    pub const fn eye_height(&self) -> f32 {
        self.config.eye_height
    }

    /// Returns the capsule centre above the actor's feet.
    #[must_use]
    pub const fn center_height(&self) -> f32 {
        self.config.center_height()
    }

    /// Returns the configured ground speed in game units per second.
    #[must_use]
    pub const fn move_speed(&self) -> f32 {
        self.config.move_speed
    }

    /// Changes the ground speed in game units per second.
    pub fn set_move_speed(&mut self, move_speed: GameUnitsPerSecond) {
        self.config.move_speed = move_speed.value();
    }

    /// Returns the tuning currently in use.
    #[must_use]
    pub const fn config(&self) -> &CharacterConfig {
        &self.config
    }

    /// Returns whether the swimming state is active.
    #[must_use]
    pub const fn is_swimming(&self) -> bool {
        self.swimming
    }

    /// Sets whether the swimming state is active.
    pub fn set_swimming(&mut self, swimming: bool) {
        self.swimming = swimming;
    }

    /// Copies vertical motion and support state from another character.
    ///
    /// A replacement physics world creates a fresh capsule; copying these
    /// fields keeps an in-progress jump or fall continuous across the swap.
    pub fn copy_vertical_motion_from(&mut self, other: &Self) {
        self.vertical_velocity = other.vertical_velocity;
        self.grounded = other.grounded;
        self.swimming = other.swimming;
    }
}

impl PhysicsWorld {
    /// Adds a kinematic capsule centred at a game-space position.
    #[must_use]
    pub fn add_character(&mut self, position: Position, config: CharacterConfig) -> Character {
        let body = self.bodies.insert(
            RigidBodyBuilder::kinematic_position_based()
                .translation(to_rapier_point(position))
                .build(),
        );
        let collider = self.colliders.insert_with_parent(
            ColliderBuilder::capsule_y(config.half_height, config.radius).build(),
            body,
            &mut self.bodies,
        );

        Character {
            body,
            collider,
            shape: Capsule::new_y(config.half_height, config.radius),
            config,
            vertical_velocity: 0.0,
            grounded: false,
            swimming: false,
        }
    }

    /// Builds a query pipeline that ignores the character capsule and sensors.
    pub(crate) fn character_query_pipeline<'a>(
        &'a self,
        character: &Character,
    ) -> QueryPipeline<'a> {
        self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            character_query_filter(character),
        )
    }

    /// Casts a shape while ignoring the character and listed colliders.
    pub(crate) fn cast_shape_ignoring(
        &self,
        character: &Character,
        ignored: &[ColliderHandle],
        start: &Pose,
        direction: Vector,
        shape: &dyn Shape,
        options: ShapeCastOptions,
    ) -> Option<ColliderCastHit> {
        let predicate = |handle: ColliderHandle, _: &Collider| !ignored.contains(&handle);
        let filter = character_query_filter(character).predicate(&predicate);
        let pipeline = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            filter,
        );
        let (handle, hit) = pipeline.cast_shape(start, direction, shape, options)?;

        Some(ColliderCastHit { handle, hit })
    }

    /// Teleports a character and clears its velocity and support.
    pub fn teleport_character(&mut self, character: &mut Character, position: Position) {
        let target = to_rapier_point(position);

        if let Some(body) = self.bodies.get_mut(character.body) {
            body.set_translation(target, true);
            body.set_next_kinematic_translation(target);
        }

        if let Some(collider) = self.colliders.get_mut(character.collider) {
            collider.set_translation(target);
        }

        character.vertical_velocity = 0.0;
        character.grounded = false;
    }

    /// Returns a character's centre in game coordinates.
    #[must_use]
    pub fn character_position(&self, character: &Character) -> Option<Position> {
        let body = self.bodies.get(character.body)?;

        Some(from_rapier_point(body.translation()))
    }

    /// Returns whether a ray from a game-space point along a direction hits static collision.
    ///
    /// The queried character's own capsule is ignored.
    #[must_use]
    pub fn ray_intersects(
        &self,
        origin: Position,
        direction: Direction,
        character: &Character,
    ) -> bool {
        let Some(direction) = to_rapier_direction(direction) else {
            return false;
        };
        let ray = Ray::new(to_rapier_point(origin), direction);
        let pipeline = self.character_query_pipeline(character);

        pipeline.cast_ray(&ray, f32::INFINITY, true).is_some()
    }
}
