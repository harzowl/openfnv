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

/// Builds the player's character tuning from loaded settings and skeleton bounds.
pub(crate) fn character_config(
    world: &World,
    half_extents: Extents,
    actor_scale: f32,
) -> CharacterConfig {
    let move_speed = move_speed_for(world, DEFAULT_SPEED_MULTIPLIER);
    let jump_height = game_setting_float(world, "fJumpHeightMin", DEFAULT_JUMP_HEIGHT);
    let swimming_multiplier =
        game_setting_float(world, "fJumpSwimmingMult", DEFAULT_JUMP_SWIMMING_MULTIPLIER);

    CharacterConfig::from_half_extents(
        half_extents,
        actor_scale,
        GameUnitsPerSecond::new(move_speed),
        GameUnits::new(jump_height),
        swimming_multiplier,
    )
}

/// Returns a finite float game setting or its documented fallback.
fn game_setting_float(world: &World, name: &str, fallback: f32) -> f32 {
    world
        .game_setting_float(name)
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
}

/// Computes ground speed from the loaded GMST values and a SpeedMult value.
pub(super) fn move_speed_for(world: &World, speed_multiplier: f32) -> f32 {
    let base_speed = game_setting_float(world, "fMoveBaseSpeed", DEFAULT_MOVE_BASE_SPEED);
    let run_multiplier = game_setting_float(world, "fMoveRunMult", DEFAULT_MOVE_RUN_MULTIPLIER);

    base_speed * speed_multiplier * 0.01 * run_multiplier
}
