//! Bottom-left runtime controls: shadows and time of day.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::world::{CellRingSettings, MAX_RING_RADIUS, MIN_RING_RADIUS};

use super::overlay::{
    OVERLAY_BACKGROUND, OVERLAY_MARGIN_PX, OVERLAY_PADDING_PX, OVERLAY_TEXT_COLOR,
};
use super::{DebugToggles, SkyWeather};

/// Marks the runtime controls panel shown with the F4 overlay.
#[derive(Component)]
pub(super) struct ControlsPanel;

/// Marks the shadows switch.
#[derive(Component)]
pub(super) struct ShadowsButton;

/// Marks the shadows switch label.
#[derive(Component)]
pub(super) struct ShadowsLabel;

/// Marks one shadow-resolution button.
#[derive(Component)]
pub(super) struct ShadowResolutionButton {
    /// Edge length of each cascade map, in texels.
    size: usize,
}

/// Shadow map resolutions offered by the overlay.
const SHADOW_RESOLUTIONS: [usize; 4] = [512, 1024, 2048, 4096];

/// Background of the selected resolution button.
const RESOLUTION_SELECTED: Color = Color::srgb(0.6, 0.45, 0.15);

/// Background of an unselected resolution button.
const RESOLUTION_UNSELECTED: Color = Color::srgba(0.2, 0.2, 0.2, 0.9);

/// Marks the ring-radius slider track.
#[derive(Component)]
pub(super) struct RingSlider;

/// Marks the ring-radius bar.
#[derive(Component)]
pub(super) struct RingFill;

/// Marks the ring-radius label.
#[derive(Component)]
pub(super) struct RingLabel;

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
pub(super) fn spawn_controls(mut commands: Commands, ring: Res<CellRingSettings>) {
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
            Visibility::Hidden,
            ControlsPanel,
        ))
        .with_children(|panel| {
            spawn_shadows(panel);
            spawn_shadow_resolution(panel);
            spawn_shadow_slider(panel);
            spawn_ring_slider(panel, ring.radius);
            spawn_time_slider(panel);
        });
}

/// Shows the runtime controls only while the F4 overlay is open.
pub(super) fn sync_visibility(
    toggles: Res<DebugToggles>,
    mut panels: Query<&mut Visibility, With<ControlsPanel>>,
) {
    let visibility = if toggles.stats_overlay {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    for mut current in &mut panels {
        *current = visibility;
    }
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

/// Spawns the four shadow-resolution buttons.
fn spawn_shadow_resolution(panel: &mut ChildSpawnerCommands) {
    panel.spawn((
        Text::new("Shadow res"),
        TextFont::from_font_size(12.0),
        TextColor(OVERLAY_TEXT_COLOR),
    ));

    panel
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for size in SHADOW_RESOLUTIONS {
                let selected = size == super::SHADOW_MAP_SIZE;

                row.spawn((
                    Button,
                    Node {
                        flex_grow: 1.0,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(if selected {
                        RESOLUTION_SELECTED
                    } else {
                        RESOLUTION_UNSELECTED
                    }),
                    Interaction::default(),
                    ShadowResolutionButton { size },
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new(size.to_string()),
                        TextFont::from_font_size(12.0),
                        TextColor(OVERLAY_TEXT_COLOR),
                    ));
                });
            }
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

/// Spawns the full-detail ring slider and its label.
fn spawn_ring_slider(panel: &mut ChildSpawnerCommands, radius: i32) {
    let part = (radius.clamp(MIN_RING_RADIUS, MAX_RING_RADIUS) - MIN_RING_RADIUS) as f32
        / (MAX_RING_RADIUS - MIN_RING_RADIUS) as f32;

    spawn_track(panel, RingSlider, RingFill, part * 100.0);
    panel.spawn((
        Text::new(ring_label(radius)),
        TextFont::from_font_size(14.0),
        TextColor(OVERLAY_TEXT_COLOR),
        RingLabel,
    ));
}

/// Returns the ring-size label.
fn ring_label(radius: i32) -> String {
    let side = radius.clamp(MIN_RING_RADIUS, MAX_RING_RADIUS) * 2 + 1;

    format!("Ring: {side}x{side}")
}

/// Applies the time-of-day slider and its label.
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
pub(super) fn spawn_track<T: Component, F: Component>(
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

/// Returns the pressed slider's position in `0..=1`.
fn slider_fraction<M: Component>(
    sliders: &Query<(&Interaction, &RelativeCursorPosition), With<M>>,
) -> Option<f32> {
    for (interaction, cursor) in sliders {
        if *interaction == Interaction::Pressed
            && let Some(position) = cursor.normalized
        {
            return Some((position.x + 0.5).clamp(0.0, 1.0));
        }
    }

    None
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

    if let Some(part) = slider_fraction(&sliders) {
        toggles.shadow_fill = part;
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

/// Applies the shadow-resolution buttons and highlights the selected one.
pub(super) fn shadow_resolution(
    mut toggles: ResMut<DebugToggles>,
    mut buttons: Query<(&Interaction, &ShadowResolutionButton, &mut BackgroundColor)>,
) {
    for (interaction, button, mut background) in &mut buttons {
        if *interaction == Interaction::Pressed {
            toggles.shadow_resolution = button.size;
        }

        let desired = if button.size == toggles.shadow_resolution {
            RESOLUTION_SELECTED
        } else {
            RESOLUTION_UNSELECTED
        };

        if background.0 != desired {
            background.0 = desired;
        }
    }
}

/// Applies the full-detail ring slider.
pub(super) fn ring(
    mut settings: ResMut<CellRingSettings>,
    sliders: Query<(&Interaction, &RelativeCursorPosition), With<RingSlider>>,
    mut fills: Query<&mut Node, With<RingFill>>,
    mut labels: Query<&mut Text, With<RingLabel>>,
) {
    if let Some(part) = slider_fraction(&sliders) {
        let span = (MAX_RING_RADIUS - MIN_RING_RADIUS) as f32;
        let radius = MIN_RING_RADIUS + (part * span).round() as i32;

        settings.radius = radius.clamp(MIN_RING_RADIUS, MAX_RING_RADIUS);
    }

    let part = (settings.radius.clamp(MIN_RING_RADIUS, MAX_RING_RADIUS) - MIN_RING_RADIUS) as f32
        / (MAX_RING_RADIUS - MIN_RING_RADIUS) as f32;

    for mut fill in &mut fills {
        fill.width = Val::Percent(part * 100.0);
    }

    for mut text in &mut labels {
        text.0 = ring_label(settings.radius);
    }
}

/// Applies the time-of-day slider.
pub(super) fn time(
    mut weather: ResMut<SkyWeather>,
    sliders: Query<(&Interaction, &RelativeCursorPosition), With<TimeSlider>>,
    mut fills: Query<&mut Node, With<TimeFill>>,
    mut labels: Query<&mut Text, With<TimeLabel>>,
) {
    if let Some(part) = slider_fraction(&sliders) {
        weather.set_hour(part * 24.0);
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
