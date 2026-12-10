//! Bottom-left runtime controls: shadows and time of day.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use openfnv_formats::esm::WeatherTime;

use super::overlay::{
    OVERLAY_BACKGROUND, OVERLAY_MARGIN_PX, OVERLAY_PADDING_PX, OVERLAY_TEXT_COLOR,
};
use super::{DebugToggles, SkyWeather};

/// Marks the shadows switch.
#[derive(Component)]
pub(super) struct ShadowsButton;

/// Marks the shadows switch label.
#[derive(Component)]
pub(super) struct ShadowsLabel;

/// Marks the shadow-fill slider track.
#[derive(Component)]
pub(super) struct ShadowSlider;

/// Marks the shadow-fill bar.
#[derive(Component)]
pub(super) struct ShadowFill;

/// Marks the shadow-fill label.
#[derive(Component)]
pub(super) struct ShadowFillLabel;

/// Marks the time-of-day slider track.
#[derive(Component)]
pub(super) struct TimeSlider;

/// Marks the time-of-day bar.
#[derive(Component)]
pub(super) struct TimeFill;

/// Marks the time-of-day label.
#[derive(Component)]
pub(super) struct TimeLabel;

/// Spawns the bottom-left controls.
pub(super) fn spawn_controls(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(OVERLAY_MARGIN_PX),
                bottom: Val::Px(OVERLAY_MARGIN_PX),
                width: Val::Px(260.0),
                padding: UiRect::all(Val::Px(OVERLAY_PADDING_PX)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(OVERLAY_BACKGROUND),
            GlobalZIndex(20),
        ))
        .with_children(|panel| {
            spawn_shadows(panel);
            spawn_shadow_slider(panel);
            spawn_time_slider(panel);
        });
}

/// Spawns the shadows switch.
fn spawn_shadows(panel: &mut ChildSpawnerCommands) {
    panel
        .spawn((
            Button,
            Node {
                padding: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.2, 0.2, 0.2, 0.9)),
            Interaction::default(),
            ShadowsButton,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("Shadows: off"),
                TextFont::from_font_size(14.0),
                TextColor(OVERLAY_TEXT_COLOR),
                ShadowsLabel,
            ));
        });
}

/// Spawns the shadow-fill slider and its label.
fn spawn_shadow_slider(panel: &mut ChildSpawnerCommands) {
    spawn_track(panel, ShadowSlider, ShadowFill, 100.0);
    panel.spawn((
        Text::new("Shadow fill: 100%"),
        TextFont::from_font_size(14.0),
        TextColor(OVERLAY_TEXT_COLOR),
        ShadowFillLabel,
    ));
}

/// Spawns the time-of-day slider and its label.
fn spawn_time_slider(panel: &mut ChildSpawnerCommands) {
    spawn_track(panel, TimeSlider, TimeFill, 37.5);
    panel.spawn((
        Text::new("Time 09:00"),
        TextFont::from_font_size(14.0),
        TextColor(OVERLAY_TEXT_COLOR),
        TimeLabel,
    ));
}

/// Spawns one horizontal slider track with an initial fill percentage.
fn spawn_track<T: Component, F: Component>(
    panel: &mut ChildSpawnerCommands,
    slider: T,
    fill: F,
    percent: f32,
) {
    panel
        .spawn((
            Button,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(18.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.9)),
            Interaction::default(),
            RelativeCursorPosition::default(),
            slider,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(percent),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.9, 0.7, 0.2)),
                fill,
            ));
        });
}

/// Applies the shadow switch and the shadow-fill slider.
pub(super) fn shadows(
    mut toggles: ResMut<DebugToggles>,
    buttons: Query<&Interaction, (Changed<Interaction>, With<ShadowsButton>)>,
    sliders: Query<(&Interaction, &RelativeCursorPosition), With<ShadowSlider>>,
    mut fills: Query<&mut Node, With<ShadowFill>>,
    mut labels: Query<(&mut Text, Option<&ShadowsLabel>, Option<&ShadowFillLabel>)>,
) {
    for interaction in &buttons {
        if *interaction == Interaction::Pressed {
            toggles.shadows = !toggles.shadows;
        }
    }

    for (interaction, cursor) in &sliders {
        if *interaction == Interaction::Pressed
            && let Some(position) = cursor.normalized
        {
            toggles.shadow_fill = (position.x + 0.5).clamp(0.0, 1.0);
        }
    }

    for mut fill in &mut fills {
        fill.width = Val::Percent(toggles.shadow_fill * 100.0);
    }

    for (mut text, switch_label, fill_label) in &mut labels {
        if switch_label.is_some() {
            text.0 = format!("Shadows: {}", if toggles.shadows { "on" } else { "off" });
        }

        if fill_label.is_some() {
            text.0 = format!("Shadow fill: {:.0}%", toggles.shadow_fill * 100.0);
        }
    }
}

/// Applies the time-of-day slider.
pub(super) fn time(
    mut weather: ResMut<SkyWeather>,
    sliders: Query<(&Interaction, &RelativeCursorPosition), With<TimeSlider>>,
    mut fills: Query<&mut Node, With<TimeFill>>,
    mut labels: Query<&mut Text, With<TimeLabel>>,
) {
    for (interaction, cursor) in &sliders {
        if *interaction == Interaction::Pressed
            && let Some(position) = cursor.normalized
        {
            let part = (position.x + 0.5).clamp(0.0, 1.0);

            weather.hour = part * 24.0;
            weather.time = time_of_day(weather.hour);
        }
    }

    for mut fill in &mut fills {
        fill.width = Val::Percent(weather.hour / 24.0 * 100.0);
    }

    for mut text in &mut labels {
        text.0 = format!(
            "Time {:02.0}:{:02.0}",
            weather.hour.floor(),
            (weather.hour.fract() * 60.0).floor()
        );
    }
}

/// Picks the weather colour slot nearest an hour.
fn time_of_day(hour: f32) -> WeatherTime {
    match hour {
        h if h < 5.0 => WeatherTime::Night,
        h if h < 7.0 => WeatherTime::Sunrise,
        h if h < 11.0 => WeatherTime::Day,
        h if h < 13.0 => WeatherTime::HighNoon,
        h if h < 17.0 => WeatherTime::Day,
        h if h < 19.5 => WeatherTime::Sunset,
        _ => WeatherTime::Night,
    }
}
