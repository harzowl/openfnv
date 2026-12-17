//! Synchronizes schema-linked session settings with the live session.

use bevy::prelude::*;
use openfnv_core::{GameTime, GameUnitsPerSecond, Seconds};
use openfnv_render::RenderSettings;

use crate::SessionHost;

/// Applies runtime setting edits to the session before the frame step.
pub(crate) fn apply(settings: Option<Res<RenderSettings>>, host: Option<ResMut<SessionHost>>) {
    let (Some(settings), Some(mut host)) = (settings, host) else {
        return;
    };

    if !settings.is_changed() {
        return;
    }

    let Some(session) = host.session.as_mut() else {
        return;
    };
    session.set_quest_script_delay(Seconds::new(
        settings.settings().gameplay.quest_script_delay,
    ));

    let debug = &settings.settings().debug;

    if (session.move_speed() - debug.move_speed).abs() > f32::EPSILON {
        session.set_move_speed(GameUnitsPerSecond::new(debug.move_speed));
    }

    if session.is_flying() != debug.flying {
        session.set_flying(debug.flying);
    }

    if (session.game_hour().hours() - debug.game_hour).abs() > 1.0e-4 {
        session.set_game_hour(GameTime::from_hours(debug.game_hour));
    }

    if session.cell_radius() != settings.cell_radius() {
        session.set_cell_radius(settings.cell_radius());
    }
}

/// Writes the session clock back into debug settings without flagging a change.
pub(crate) fn store_clock(
    settings: Option<ResMut<RenderSettings>>,
    host: Option<Res<SessionHost>>,
) {
    let (Some(mut settings), Some(host)) = (settings, host) else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let hour = session.game_hour().hours();
    settings
        .bypass_change_detection()
        .settings_mut()
        .debug
        .game_hour = hour;
}
