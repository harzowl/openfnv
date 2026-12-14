//! Time-of-day slider controls in the temporary F4 debug panel.
// TODO(#266): remove with the retail console and UI.

use bevy::prelude::*;

use crate::SessionHost;
use crate::debug::format_clock;

use super::update_slider_display;

/// Number of minutes in one day.
const MINUTES_PER_DAY: f32 = 1440.0;

/// Last selectable minute before midnight.
const LAST_MINUTE: f32 = 1439.0;

/// The label showing the current game time.
#[derive(Component)]
pub(crate) struct TimeValueText;

/// The time slider track that receives pointer coordinates.
#[derive(Component)]
pub(crate) struct TimeSliderTrack;

/// The filled portion of the time slider.
#[derive(Component)]
pub(crate) struct TimeSliderFill;

/// Maps a normalized slider fraction to a game hour at minute resolution.
pub(crate) fn hour_from_fraction(fraction: f32) -> f32 {
    let minutes = (fraction.clamp(0.0, 1.0) * MINUTES_PER_DAY)
        .floor()
        .min(LAST_MINUTE);

    minutes / 60.0
}

/// Maps a game hour to a clamped normalized slider fraction.
pub(crate) fn fraction_from_hour(hour: f32) -> f32 {
    let minutes = (hour.rem_euclid(24.0) * 60.0).floor().min(LAST_MINUTE);

    minutes / MINUTES_PER_DAY
}

/// Updates the time label and slider fill from the session clock.
pub(crate) fn update_time(
    host: Option<Res<SessionHost>>,
    mut value_text: Query<&mut Text, With<TimeValueText>>,
    mut fill: Query<&mut Node, With<TimeSliderFill>>,
) {
    let Some(session) = host.as_ref().and_then(|host| host.session.as_ref()) else {
        return;
    };
    let hour = session.game_hour();

    update_slider_display(
        format!("Time {}", format_clock(hour)),
        fraction_from_hour(hour),
        &mut value_text,
        &mut fill,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_fraction_maps_to_minute_resolution() {
        assert_eq!(hour_from_fraction(0.0), 0.0);
        assert_eq!(hour_from_fraction(0.5), 12.0);
        assert_eq!(hour_from_fraction(1.0), LAST_MINUTE / 60.0);
        assert!((fraction_from_hour(10.5) - 0.4375).abs() < 1e-6);
        assert_eq!(fraction_from_hour(24.0), 0.0);
    }
}
