//! The Bevy plugin that forwards input and frames to the session.

use bevy::clipboard::ClipboardPlugin;
use bevy::input::ButtonInput;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButton};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use openfnv_core::Seconds;

use crate::GameAssets;
use crate::SessionHost;
use crate::collision_service::CollisionService;
use crate::console::{self, ConsoleState};
use crate::debug;
use crate::input::{look_rotation, map_input};
use crate::menu::{self, StartMenu};
use crate::save::quick_save_on_f5_f9;
use crate::save_catalog;
use crate::screenshot::screenshot_on_f12;
use crate::session_settings;
use crate::ui::reticle;
use crate::ui::toast;

/// Runs the session in Bevy's `Update` schedule and starts the collision worker.
pub struct OpenFnvSessionPlugin;

impl Plugin for OpenFnvSessionPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ClipboardPlugin>() {
            app.add_plugins(ClipboardPlugin);
        }

        app.add_message::<KeyboardInput>()
            .init_resource::<SessionHost>()
            .init_resource::<debug::DebugUi>()
            .init_resource::<StartMenu>()
            .init_resource::<save_catalog::SaveCatalog>()
            .init_resource::<toast::Toasts>()
            .init_resource::<ConsoleState>()
            .init_resource::<console::ConsoleMetrics>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(
                Startup,
                (
                    menu::layout::setup,
                    console::setup,
                    reticle::setup,
                    debug::setup,
                    debug::panel::setup,
                    toast::setup,
                    start_collision_worker,
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        debug::toggle,
                        screenshot_on_f12,
                        quick_save_on_f5_f9,
                        menu::interact::interact,
                        console::interact,
                        debug::panel::interact_tabs,
                        debug::panel::scroll,
                        menu::settings::interact,
                        debug::panel::cycle::interact_weather_cycle,
                        session_settings::apply,
                        step_session,
                        session_settings::store_clock,
                        refresh_collision,
                        apply_collision,
                    )
                        .chain(),
                    (
                        save_catalog::poll,
                        menu::update::update,
                        debug::panel::update_visibility,
                        debug::panel::update_tabs,
                        menu::settings::update,
                        menu::settings::update_row_hover,
                        menu::settings::slider::update_hover,
                        debug::panel::cycle::update_hover,
                        console::update,
                        debug::update,
                        reticle::update,
                        toast::update,
                        update_cursor,
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

/// Samples input and advances the session by the frame delta.
fn step_session(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    menu: Option<Res<StartMenu>>,
    console: Option<Res<ConsoleState>>,
    debug_ui: Option<Res<debug::DebugUi>>,
    mut host: ResMut<SessionHost>,
) {
    if menu::is_modal_open(menu.as_deref(), console.as_deref()) {
        host.input = openfnv_game::Input::default();

        return;
    }

    host.input = map_input(&keys);

    if !debug_ui.is_some_and(|ui| ui.panel_visible) {
        host.input.look = look_rotation(motion.delta);
    }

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

    session.step(frame, Seconds::new(delta));
    input.jump = false;
}

/// Locks the cursor during gameplay and releases it while a menu, console or
/// debug panel is open.
fn update_cursor(
    menu: Option<Res<StartMenu>>,
    console: Option<Res<ConsoleState>>,
    debug_ui: Option<Res<debug::DebugUi>>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let panel_open = debug_ui.is_some_and(|ui| ui.panel_visible);
    let modal = menu::is_modal_open(menu.as_deref(), console.as_deref()) || panel_open;
    let visible = modal;
    let grab_mode = if modal {
        CursorGrabMode::None
    } else {
        CursorGrabMode::Locked
    };

    for mut cursor in &mut cursors {
        if cursor.visible != visible || cursor.grab_mode != grab_mode {
            cursor.visible = visible;
            cursor.grab_mode = grab_mode;
        }
    }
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

    match CollisionService::builder()
        .assets(assets.source_handle())
        .world(session.world_handle())
        .models(assets.model_cache_handle())
        .build()
    {
        Ok(service) => {
            commands.insert_resource(service);
            tracing::info!("collision worker started");
        }
        Err(error) => tracing::error!(%error, "collision worker failed to start"),
    }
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

    let Some(session) = host.session.as_ref() else {
        return;
    };

    if session.cell_window_pending() {
        return;
    }

    service.request_revision(
        pose.cell,
        render_settings.cell_radius(),
        session.cell_payload_revision(),
    );
}

/// Swaps in a prepared static world when it matches the current cell.
fn apply_collision(mut host: ResMut<SessionHost>, service: Option<ResMut<CollisionService>>) {
    let Some(mut service) = service else {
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

        let physics = match prepared.result {
            Ok(physics) => physics,
            Err(error) => {
                tracing::warn!(
                    cell = prepared.cell.raw(),
                    radius = prepared.radius,
                    %error,
                    "collision build failed"
                );
                continue;
            }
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
