//! Keyboard and mouse mapping into the game's movement and look intents.

use bevy::input::mouse::{AccumulatedMouseMotion, MouseButton};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use openfnv_engine::GamePhysics;
use openfnv_game::{LookIntent, MoveIntent, Player, PlayerSet};

/// Mouse look sensitivity in radians per physical pixel.
const MOUSE_SENSITIVITY: f32 = 0.002;

/// Reads the window input and writes the player intents.
pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CursorLock>().add_systems(
            Update,
            (
                toggle_cursor_lock,
                grab_cursor,
                read_player_input,
                toggle_debug_flight,
            )
                .chain()
                .before(PlayerSet::Look),
        );
    }
}

/// Whether the cursor is released for the HUD and overlays.
#[derive(Resource, Default)]
struct CursorLock {
    /// True while the cursor is visible and the mouse can click UI.
    unlocked: bool,
}

/// `Middle mouse` releases or recaptures the cursor.
fn toggle_cursor_lock(mouse: Res<ButtonInput<MouseButton>>, mut lock: ResMut<CursorLock>) {
    if mouse.just_pressed(MouseButton::Middle) {
        lock.unlocked = !lock.unlocked;
    }
}

/// TEMPORARY debug power: `V` toggles collision-free flight.
///
/// Turning flight off teleports the capsule to the current position so the
/// character controller resumes at the right place. See issue #118.
fn toggle_debug_flight(
    keys: Res<ButtonInput<KeyCode>>,
    mut physics: ResMut<GamePhysics>,
    mut players: Query<&mut Player>,
) {
    if !keys.just_pressed(KeyCode::KeyV) {
        return;
    }

    for mut player in &mut players {
        player.flying = !player.flying;

        if player.flying {
            player.grounded = false;
            player.vertical_velocity = 0.0;
        } else {
            physics.teleport_character(player.body, player.collider, player.position);
        }
    }
}

/// Grabs and hides the cursor while the primary window has focus.
fn grab_cursor(
    lock: Res<CursorLock>,
    mut window: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let Ok((window, mut cursor)) = window.single_mut() else {
        return;
    };

    if !window.focused || lock.unlocked {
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
    lock: Res<CursorLock>,
    window: Query<&Window, With<PrimaryWindow>>,
    players: Query<&Player>,
    mut intent: ResMut<MoveIntent>,
    mut look: ResMut<LookIntent>,
) {
    let active = window.single().is_ok_and(|window| window.focused) && !lock.unlocked;

    if !active {
        intent.direction = Vec2::ZERO;
        intent.forward = 0.0;
        intent.right = 0.0;
        intent.up = 0.0;
        intent.jump = false;
        intent.run = false;
        look.yaw_delta = 0.0;
        look.pitch_delta = 0.0;

        return;
    }

    let forward_pressed = keys.pressed(KeyCode::KeyW);
    let back_pressed = keys.pressed(KeyCode::KeyS);
    let right_pressed = keys.pressed(KeyCode::KeyD);
    let left_pressed = keys.pressed(KeyCode::KeyA);
    let down_pressed = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);

    // Movement is in world XZ, so WASD follows the yaw the player sees.
    let yaw = players.single().map_or(0.0, |player| player.yaw);
    let forward = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    let direction =
        axis(forward_pressed, back_pressed, forward) + axis(right_pressed, left_pressed, right);

    intent.direction = direction.normalize_or_zero();
    intent.forward = axis_value(forward_pressed, back_pressed);
    intent.right = axis_value(right_pressed, left_pressed);
    intent.up = axis_value(keys.pressed(KeyCode::Space), down_pressed);
    // Jump is a request, not a held state. Set it on the press and leave it for
    // the next fixed tick to consume. Assigning `just_pressed` every frame
    // drops the request on a frame that runs no fixed tick.
    if keys.just_pressed(KeyCode::Space) {
        intent.jump = true;
    }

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

/// Returns `1`, `-1`, or `0` for one axis.
fn axis_value(positive: bool, negative: bool) -> f32 {
    match (positive, negative) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, read_player_input)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<CursorLock>()
            .init_resource::<MoveIntent>()
            .init_resource::<LookIntent>();

        app.world_mut().spawn((
            Window {
                focused: true,
                ..Window::default()
            },
            PrimaryWindow,
        ));
        app
    }

    #[test]
    fn jump_request_survives_a_frame_without_a_fixed_tick() {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);

        app.update();
        assert!(app.world().resource::<MoveIntent>().jump);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear_just_pressed(KeyCode::Space);
        app.update();

        assert!(app.world().resource::<MoveIntent>().jump);
    }
}
