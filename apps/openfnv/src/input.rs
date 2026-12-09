//! Keyboard and mouse mapping into the game's movement and look intents.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use openfnv_game::{LookIntent, MoveIntent, Player, PlayerSet};

/// Mouse look sensitivity in radians per physical pixel.
const MOUSE_SENSITIVITY: f32 = 0.002;

/// Reads the window input and writes the player intents.
pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (grab_cursor, read_player_input).before(PlayerSet::Look),
        );
    }
}

/// Grabs and hides the cursor while the primary window has focus.
fn grab_cursor(mut window: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    let Ok((window, mut cursor)) = window.single_mut() else {
        return;
    };

    if !window.focused {
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;

        return;
    }

    cursor.visible = false;
    if cursor.grab_mode == CursorGrabMode::None {
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

/// Maps WASD, jump, run, and mouse motion onto the game resources.
fn read_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<AccumulatedMouseMotion>,
    window: Query<&Window, With<PrimaryWindow>>,
    players: Query<&Player>,
    mut intent: ResMut<MoveIntent>,
    mut look: ResMut<LookIntent>,
) {
    let active = window.single().is_ok_and(|window| window.focused);
    if !active {
        intent.direction = Vec2::ZERO;
        intent.jump = false;
        intent.run = false;
        look.yaw_delta = 0.0;
        look.pitch_delta = 0.0;

        return;
    }

    // Movement is in world XZ, so WASD follows the yaw the player sees.
    let yaw = players.single().map_or(0.0, |player| player.yaw);
    let forward = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    let direction = axis(
        keys.pressed(KeyCode::KeyW),
        keys.pressed(KeyCode::KeyS),
        forward,
    ) + axis(
        keys.pressed(KeyCode::KeyD),
        keys.pressed(KeyCode::KeyA),
        right,
    );

    intent.direction = direction.normalize_or_zero();
    intent.jump = keys.just_pressed(KeyCode::Space);
    intent.run = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    look.yaw_delta = -mouse.delta.x * MOUSE_SENSITIVITY;
    look.pitch_delta = -mouse.delta.y * MOUSE_SENSITIVITY;
}

/// Returns the axis contribution when exactly one of two directions is held.
fn axis(positive: bool, negative: bool, direction: Vec2) -> Vec2 {
    if positive == negative {
        return Vec2::ZERO;
    }

    if positive { direction } else { -direction }
}
