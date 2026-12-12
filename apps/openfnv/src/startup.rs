//! Loading screen for the initial world load.

use bevy::prelude::*;
use openfnv_game::{TerrainLodReady, WorldReady};
use tracing::info;

/// Background colour of the loading screen.
const LOADING_BACKGROUND: Color = Color::srgb(0.02, 0.02, 0.02);

/// Title colour of the loading screen.
const LOADING_TITLE_COLOR: Color = Color::srgb(0.85, 0.75, 0.45);

/// Hint colour of the loading screen.
const LOADING_HINT_COLOR: Color = Color::srgb(0.6, 0.6, 0.6);

/// Title text size in logical pixels.
const LOADING_TITLE_SIZE: f32 = 32.0;

/// Hint text size in logical pixels.
const LOADING_HINT_SIZE: f32 = 16.0;

/// Gap between the loading labels in logical pixels.
const LOADING_GAP: f32 = 12.0;

/// Loading screen z-index, above the game HUD and panels.
const LOADING_Z_INDEX: i32 = 100;

/// Render frames the loading screen stays up after the world reports ready.
const LOADING_SETTLE_FRAMES: u8 = 1;

/// Marks the full-screen loading screen.
#[derive(Component)]
pub(crate) struct LoadingScreen;

/// Marks the loading phase label.
#[derive(Component)]
pub(crate) struct LoadingHint;

/// Waits for the first render frames after the world reports ready.
#[derive(Default, Resource)]
pub(crate) struct LoadingSettle {
    /// Frames rendered since the world reported ready.
    frames: u8,
}

/// Registers the loading screen and its phase updates.
pub(crate) fn add_loading_systems(app: &mut App) {
    app.init_resource::<LoadingSettle>()
        .add_systems(
            PreStartup,
            spawn_loading_screen.before(openfnv_game::InitialLoad),
        )
        .add_systems(
            Update,
            (update_loading_phase, hide_loading_screen_when_ready),
        );
}

/// Spawns the loading screen before the initial target cell loads.
pub(crate) fn spawn_loading_screen(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundColor(LOADING_BACKGROUND),
            GlobalZIndex(LOADING_Z_INDEX),
            LoadingScreen,
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(LOADING_GAP),
                    ..default()
                })
                .with_children(|content| {
                    content.spawn((
                        Text::new("Loading..."),
                        TextFont::from_font_size(LOADING_TITLE_SIZE),
                        TextColor(LOADING_TITLE_COLOR),
                    ));
                    content.spawn((
                        Text::new("Preparing the world"),
                        TextFont::from_font_size(LOADING_HINT_SIZE),
                        TextColor(LOADING_HINT_COLOR),
                        LoadingHint,
                    ));
                });
        });

    info!("loading screen shown");
}

/// Shows the current loading phase.
pub(crate) fn update_loading_phase(
    ready: Res<WorldReady>,
    lod: Res<TerrainLodReady>,
    mut hints: Query<&mut Text, With<LoadingHint>>,
) {
    let phase = if !ready.ready {
        "Preparing the world"
    } else if !lod.ready {
        "Generating LOD"
    } else {
        "Starting"
    };

    for mut hint in &mut hints {
        if hint.0 != phase {
            hint.0 = phase.to_string();
        }
    }
}

/// Removes the loading screen once the initial world load is done.
pub(crate) fn hide_loading_screen_when_ready(
    ready: Res<WorldReady>,
    lod: Res<TerrainLodReady>,
    mut settle: ResMut<LoadingSettle>,
    mut commands: Commands,
    screens: Query<Entity, With<LoadingScreen>>,
) {
    if !ready.ready || !lod.ready {
        return;
    }

    if settle.frames < LOADING_SETTLE_FRAMES {
        settle.frames += 1;
        return;
    }

    if screens.is_empty() {
        return;
    }

    for entity in &screens {
        commands.entity(entity).despawn();
    }

    info!("loading screen hidden");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loading_screens(app: &mut App) -> usize {
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<LoadingScreen>>();

        query.iter(app.world()).count()
    }

    #[test]
    fn the_loading_screen_is_removed_once_the_world_is_ready() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<WorldReady>()
            .init_resource::<TerrainLodReady>()
            .init_resource::<LoadingSettle>()
            .add_systems(Startup, spawn_loading_screen)
            .add_systems(
                Update,
                (update_loading_phase, hide_loading_screen_when_ready),
            );

        app.update();
        assert_eq!(loading_screens(&mut app), 1);

        app.world_mut().resource_mut::<WorldReady>().ready = true;
        app.world_mut().resource_mut::<TerrainLodReady>().ready = true;
        app.world_mut().resource_mut::<LoadingSettle>().frames = LOADING_SETTLE_FRAMES;
        app.update();
        assert_eq!(loading_screens(&mut app), 0);
    }
}
