//! Character tuning and movement constants.

use openfnv_core::{Extents, GameUnits, GameUnitsPerSecond};
use openfnv_physics::CharacterConfig;
use openfnv_world::World;

/// Fallback ground speed before loaded GMST values override it.
///
/// `fMoveBaseSpeed` is 77 and `fMoveRunMult` 4 in `FalloutNV.esm`.
const DEFAULT_MOVE_BASE_SPEED: f32 = 77.0;

/// Fallback run multiplier before loaded GMST values override it.
const DEFAULT_MOVE_RUN_MULTIPLIER: f32 = 4.0;

/// Fallback minimum jump height before loaded GMST values override it.
const DEFAULT_JUMP_HEIGHT: f32 = 64.0;

/// Fallback swimming jump-height multiplier before loaded GMST values override it.
const DEFAULT_JUMP_SWIMMING_MULTIPLIER: f32 = 2.0;

/// Player actor-value SpeedMult before equipment and condition modifiers.
const DEFAULT_SPEED_MULTIPLIER: f32 = 100.0;

/// Builds the shared humanoid character tuning for one speed.
fn build_character_config(
    world: &World,
    half_extents: Extents,
    actor_scale: f32,
    move_speed: f32,
) -> CharacterConfig {
    let jump_height =
        crate::character::game_setting_or(world, "fJumpHeightMin", DEFAULT_JUMP_HEIGHT);
    let swimming_multiplier = crate::character::game_setting_or(
        world,
        "fJumpSwimmingMult",
        DEFAULT_JUMP_SWIMMING_MULTIPLIER,
    );

    CharacterConfig::from_half_extents(
        half_extents,
        actor_scale,
        GameUnitsPerSecond::new(move_speed),
        GameUnits::new(jump_height),
        swimming_multiplier,
    )
}

/// Builds the player's character tuning from loaded settings and skeleton bounds.
pub(crate) fn character_config(
    world: &World,
    half_extents: Extents,
    actor_scale: f32,
) -> CharacterConfig {
    build_character_config(
        world,
        half_extents,
        actor_scale,
        move_speed_for(world, DEFAULT_SPEED_MULTIPLIER),
    )
}

/// Builds non-player actor tuning using the retail walking speed.
pub(crate) fn actor_character_config(
    world: &World,
    half_extents: Extents,
    actor_scale: f32,
) -> CharacterConfig {
    let mut config = build_character_config(
        world,
        half_extents,
        actor_scale,
        walk_speed_for(world, DEFAULT_SPEED_MULTIPLIER),
    );

    // TODO(#545): verify actor vertical physics and falls against retail,
    // while package travel seats actors on the ground and uses planar collision.
    config.gravity = 0.0;

    config
}

/// Computes ground speed from the loaded GMST values and a SpeedMult value.
pub(crate) fn move_speed_for(world: &World, speed_multiplier: f32) -> f32 {
    walk_speed_for(world, speed_multiplier)
        * crate::character::game_setting_or(world, "fMoveRunMult", DEFAULT_MOVE_RUN_MULTIPLIER)
}

/// Computes walking speed from the loaded base speed and a SpeedMult value.
pub(crate) fn walk_speed_for(world: &World, speed_multiplier: f32) -> f32 {
    let base_speed =
        crate::character::game_setting_or(world, "fMoveBaseSpeed", DEFAULT_MOVE_BASE_SPEED);

    base_speed * speed_multiplier * 0.01
}
