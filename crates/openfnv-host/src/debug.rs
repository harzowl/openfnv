//! Temporary fly-mode help and state overlay.
// TODO(#239): remove with the retail console and UI.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

use crate::SessionHost;

/// Overlay visibility and smoothed frame rate.
#[derive(Resource, Default)]
pub(crate) struct DebugOverlay {
    /// Whether F3 shows the overlay.
    visible: bool,

    /// Smoothed frames per second.
    fps: f32,
}

/// The overlay text entity.
#[derive(Component)]
pub(crate) struct DebugText;

/// Spawns the overlay text.
pub(crate) fn setup(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: bevy::text::FontSize::Px(16.0),
            ..TextFont::default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(8.0),
            ..Node::default()
        },
        DebugText,
    ));
}

/// Toggles the overlay on F3.
pub(crate) fn toggle(keys: Res<ButtonInput<KeyCode>>, mut overlay: ResMut<DebugOverlay>) {
    if keys.just_pressed(KeyCode::F3) {
        overlay.visible = !overlay.visible;
    }
}

/// Smooths the frame rate every frame and rewrites the text while F3 shows the overlay.
pub(crate) fn update(
    time: Res<Time>,
    host: Option<Res<SessionHost>>,
    mut overlay: ResMut<DebugOverlay>,
    mut text: Query<(&mut Text, &mut Node), With<DebugText>>,
) {
    let delta = time.delta_secs();

    if delta > 0.0 {
        overlay.fps = overlay.fps * 0.9 + (1.0 / delta) * 0.1;
    }

    let Ok((mut text, mut node)) = text.single_mut() else {
        return;
    };
    node.display = if overlay.visible {
        Display::Flex
    } else {
        Display::None
    };

    if !overlay.visible {
        return;
    }

    let Some(host) = host else {
        return;
    };
    let Some(pose) = host.pose() else {
        text.0 = "no session".to_string();

        return;
    };
    let position = pose.transform.position;
    let rotation = pose.transform.rotation;
    let flying = host
        .session
        .as_ref()
        .is_some_and(|session| session.is_flying());

    text.0 = format!(
        "FPS {:.1}\ncell {:08x}\npos {:.1} {:.1} {:.1}\nrot {:.3} {:.3} {:.3}\nhour {:.2}\nfly {}\nsprint {}",
        overlay.fps,
        pose.cell.raw(),
        position.x,
        position.y,
        position.z,
        rotation.pitch,
        rotation.roll,
        rotation.yaw,
        host.session
            .as_ref()
            .map_or(0.0, |session| session.game_hour()),
        if flying { "on" } else { "off" },
        if host.input.sprint { "on" } else { "off" },
    );
}
