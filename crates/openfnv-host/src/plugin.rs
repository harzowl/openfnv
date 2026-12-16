//! The Bevy plugin that forwards input and frames to the session.

use crate::GameAssets;
use crate::SessionHost;
use crate::collision_service::CollisionService;
use crate::crosshair;
use crate::debug;
use crate::debug_panel;
use crate::debug_settings;
use crate::input::{look_rotation, map_input};
use crate::screenshot::screenshot_on_f12;
use crate::toast;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButton};
use bevy::log::warn;
use bevy::prelude::*;

/// Runs the session in Bevy's `Update` schedule and starts the collision worker.
pub struct OpenFnvSessionPlugin;

impl Plugin for OpenFnvSessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionHost>()
            .init_resource::<debug::DebugUi>()
            .init_resource::<toast::Toasts>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(
                Startup,
                (
                    debug::setup,
                    debug_panel::setup,
                    crosshair::setup,
                    toast::setup,
                    start_collision_worker,
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        debug::toggle,
                        read_input,
                        debug_save,
                        screenshot_on_f12,
                        debug_panel::interact_tabs,
                        debug_panel::interact_in_game,
                        debug_panel::interact_weather_cycle,
                        debug_panel::interact_precipitation_test,
                        debug_panel::scroll,
                        debug_settings::apply,
                        step_session,
                        debug_settings::store_clock,
                        refresh_collision,
                        apply_collision,
                    )
                        .chain(),
                    (
                        debug::update,
                        crosshair::update,
                        debug_panel::update_visibility,
                        debug_panel::update_tabs,
                        debug_panel::update_in_game,
                        toast::update,
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

/// Reads the keyboard and accumulated mouse motion into the session input.
fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    debug_ui: Option<Res<debug::DebugUi>>,
    mut host: ResMut<SessionHost>,
) {
    host.input = map_input(&keys);

    if !debug_ui.is_some_and(|ui| ui.panel_visible) {
        host.input.look = look_rotation(motion.delta);
    }
}

/// Handles the debug save and load keys.
// TODO(#134): remove the debug keys with the retail save path.
fn debug_save(keys: Res<ButtonInput<KeyCode>>, mut host: ResMut<SessionHost>) {
    let Some(path) = host.save_path.clone() else {
        return;
    };

    if keys.just_pressed(KeyCode::F5)
        && let Some(session) = host.session.as_ref()
        && let Err(error) = session.save(&path)
    {
        warn!("debug save failed: {error}");
    }

    if keys.just_pressed(KeyCode::F9)
        && let Some(session) = host.session.as_mut()
        && let Err(error) = session.load(&path)
    {
        warn!("debug load failed: {error}");
    }
}

/// Advances the session by the frame delta, then clears the frame's jump flag.
fn step_session(time: Res<Time>, mut host: ResMut<SessionHost>) {
    let SessionHost { session, input, .. } = &mut *host;
    let Some(session) = session.as_mut() else {
        return;
    };
    let frame = *input;
    let delta = time.delta_secs();
    let _span = tracing::trace_span!(
        "step_session",
        delta_us = (delta.max(0.0) * 1_000_000.0) as u64
    )
    .entered();

    session.step(frame, delta);
    input.jump = false;
}

/// Starts the background static-world worker.
fn start_collision_worker(
    mut commands: Commands,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(assets) = assets else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };

    commands.insert_resource(CollisionService::new(
        assets.source_handle(),
        session.world_handle(),
    ));
    tracing::info!("collision worker started");
}

/// Requests a new static world when the player enters a new cell or window size.
fn refresh_collision(
    host: Option<Res<SessionHost>>,
    render_settings: Option<Res<openfnv_render::RenderSettings>>,
    service: Option<ResMut<CollisionService>>,
) {
    let Some(mut service) = service else {
        return;
    };
    let Some(render_settings) = render_settings else {
        return;
    };
    let Some(host) = host else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };

    service.request(pose.cell, render_settings.cell_radius());
}

/// Swaps in a prepared static world when it matches the current cell.
fn apply_collision(mut host: ResMut<SessionHost>, service: Option<ResMut<CollisionService>>) {
    let Some(service) = service else {
        return;
    };
    let Some(session) = host.session.as_mut() else {
        return;
    };
    let _span = tracing::trace_span!("apply_collision").entered();

    while let Some(prepared) = service.poll() {
        if prepared.generation != service.generation() {
            continue;
        }

        let Some(pose) = session.pose() else {
            continue;
        };

        if prepared.cell != pose.cell {
            continue;
        }

        let Some(physics) = prepared.physics else {
            continue;
        };

        if session.replace_physics(physics, prepared.cell) {
            tracing::info!(
                cell = prepared.cell.raw(),
                radius = prepared.radius,
                "collision ready"
            );
        }
    }
}
