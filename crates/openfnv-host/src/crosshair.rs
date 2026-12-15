//! Temporary centre crosshair showing whether the aimed reference can be activated.
// TODO(#292): remove with the retail HUD and reticle.

use bevy::prelude::*;

use crate::SessionHost;

/// Crosshair shown when nothing activatable is under the view line.
const DEFAULT_TEXT: &str = "><";

/// Crosshair shown when the view line picks an activatable reference in reach.
const ACTIVATABLE_TEXT: &str = "[><]";

/// Font size of the temporary crosshair in logical pixels.
const CROSSHAIR_FONT_SIZE: f32 = 18.0;

/// The crosshair text entity.
#[derive(Component)]
pub(crate) struct CrosshairText;

/// Spawns the temporary crosshair at the centre of the viewport.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn(crate::ui::centered_overlay())
        .with_children(|root| {
            root.spawn((
                Text::new(DEFAULT_TEXT),
                crate::ui::font(CROSSHAIR_FONT_SIZE),
                TextColor(Color::WHITE),
                CrosshairText,
            ));
        });
}

/// Updates the crosshair text from the session's activation target.
pub(crate) fn update(
    host: Option<Res<SessionHost>>,
    mut texts: Query<&mut Text, With<CrosshairText>>,
) {
    let can_activate = host
        .as_ref()
        .and_then(|host| host.session.as_ref())
        .is_some_and(|session| session.activation_target().is_some());
    let label = if can_activate {
        ACTIVATABLE_TEXT
    } else {
        DEFAULT_TEXT
    };

    for mut text in &mut texts {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}
