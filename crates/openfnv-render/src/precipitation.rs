//! Weather precipitation model lifecycle, blending and visibility.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_data::Weather;
use openfnv_formats_nif::is_snow_model;
use openfnv_game::Session;
use openfnv_world::WeatherFrame;

use crate::SessionHost;
use crate::precipitation_blend::{
    active_particles, current_factor, current_low_threshold, previous_factor, previous_high_for,
    transition_share,
};
use crate::precipitation_material::PrecipitationMaterial;
use crate::precipitation_root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, despawn_root, spawn_root,
};
use crate::render::{GameAssets, PlayerCamera, active_look};
use crate::scene_assets::from_bevy;
use crate::settings::RenderSettings;
use crate::sky::SkyLook;

/// Camera-positioned parent for weather precipitation roots.
#[derive(Component)]
pub(crate) struct WeatherRoot;

/// Persistent precipitation model, time and texture state.
#[derive(Resource, Default)]
pub(crate) struct PrecipitationState {
    /// Accumulated animation time in seconds while any root exists.
    time: f32,

    /// Decoded precipitation textures keyed by archive path.
    textures: HashMap<String, Handle<Image>>,

    /// Root for the active weather's precipitation model.
    current: Option<PrecipitationRoot>,

    /// Root fading out from the previous weather model.
    previous: Option<PrecipitationRoot>,

    /// Weather model path currently applied, including `None` for no model.
    active_path: Option<String>,
}

/// Inputs for one frame's root blending and visibility update.
struct FrameInputs<'a> {
    /// Session weather transition frame.
    frame: WeatherFrame,

    /// Current weather record, when present.
    current_weather: Option<&'a Weather>,

    /// Previous weather record, when present.
    previous_weather: Option<&'a Weather>,

    /// Current weather precipitation model path, when present.
    current_path: Option<&'a str>,

    /// Camera up direction in game axes.
    camera_up: [f32; 3],

    /// Elapsed frame seconds.
    delta: f32,

    /// Whether precipitation is visible in the current sky mode.
    visible: bool,
}

/// Resources read by one precipitation update frame.
#[derive(SystemParam)]
pub(crate) struct PrecipitationInputs<'w> {
    /// Walking session host.
    pub(crate) host: Option<Res<'w, SessionHost>>,

    /// Live renderer settings.
    pub(crate) settings: Res<'w, RenderSettings>,

    /// Frame timing.
    pub(crate) time: Res<'w, Time>,

    /// Game archives for precipitation models and textures.
    pub(crate) game_assets: Option<Res<'w, GameAssets>>,
}

/// Spawns the camera-relative root that parents weather precipitation.
pub(crate) fn spawn_weather_root(mut commands: Commands) {
    commands.spawn((Transform::IDENTITY, Visibility::Visible, WeatherRoot));
}

/// Updates precipitation roots, blending, animation time and visibility.
pub(crate) fn update_precipitation(
    inputs: PrecipitationInputs,
    mut assets: PrecipitationAssets,
    mut state: ResMut<PrecipitationState>,
    weather_roots: Query<Entity, With<WeatherRoot>>,
    camera: Query<&Transform, With<PlayerCamera>>,
    mut visibility: Query<&mut Visibility, With<PrecipitationRootMarker>>,
) {
    if !inputs.settings.settings().graphics.precipitation {
        clear_roots(&mut assets, &mut state);

        return;
    }

    let Some(host) = inputs.host.as_deref() else {
        clear_roots(&mut assets, &mut state);

        return;
    };

    let Some(session) = host.session.as_ref() else {
        clear_roots(&mut assets, &mut state);

        return;
    };

    let Ok(weather_root) = weather_roots.single() else {
        return;
    };

    let look = active_look(host).unwrap_or_else(SkyLook::neutral);
    let camera_up = camera_up(&camera);
    let frame = session.weather_frame();
    let world = session.world();
    let current_weather = frame.current.and_then(|form| world.weather_data(form));
    let previous_weather = frame.previous.and_then(|form| world.weather_data(form));
    let frame_inputs = FrameInputs {
        frame,
        current_weather,
        previous_weather,
        current_path: current_weather.and_then(model_path),
        camera_up,
        delta: inputs.time.delta_secs(),
        visible: look.precipitation_visible && !camera_underwater(session),
    };
    let source = inputs
        .game_assets
        .as_ref()
        .map(|assets| assets.source.clone());

    update_roots(
        &mut assets,
        &mut state,
        weather_root,
        source.as_deref(),
        frame_inputs,
        &mut visibility,
    );
}

/// Applies model switches, transition blending and visibility to both roots.
fn update_roots(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    weather_root: Entity,
    source: Option<&openfnv_assets::AssetSource>,
    inputs: FrameInputs<'_>,
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
) {
    if state.active_path.as_deref() != inputs.current_path {
        sync_model(assets, source, weather_root, inputs.current_path, state);
    }

    let share = transition_share(inputs.frame.percent, inputs.previous_weather.is_some());

    if share >= 1.0
        && let Some(old) = state.previous.take()
    {
        despawn_root(assets, old);
    }

    if state.current.is_some() || state.previous.is_some() {
        state.time += inputs.delta;
    }

    let low = inputs.current_weather.map_or(0.0, current_low_threshold);
    let high = previous_high_for(inputs.previous_weather);
    let current_factor = current_factor(share, low);
    let previous_factor = previous_factor(share, high);
    let materials = &mut assets.materials;

    if let Some(root) = state.current.as_ref() {
        apply_materials(
            materials,
            root,
            current_factor,
            state.time,
            inputs.camera_up,
        );
    }

    if let Some(root) = state.previous.as_ref() {
        apply_materials(
            materials,
            root,
            previous_factor,
            state.time,
            inputs.camera_up,
        );
    }

    for root in state
        .current
        .as_ref()
        .into_iter()
        .chain(state.previous.as_ref())
    {
        set_root_visibility(visibility, root.entity, inputs.visible);
    }
}

/// Replaces the current model root when the weather model path changes.
fn sync_model(
    assets: &mut PrecipitationAssets,
    source: Option<&openfnv_assets::AssetSource>,
    weather_root: Entity,
    path: Option<&str>,
    state: &mut PrecipitationState,
) {
    if let Some(old_current) = state.current.take() {
        if let Some(old_previous) = state.previous.take() {
            despawn_root(assets, old_previous);
        }

        state.previous = Some(old_current);
    }

    state.active_path = path.map(str::to_string);

    let (Some(path), Some(source)) = (path, source) else {
        return;
    };

    state.current = spawn_root(
        assets,
        source,
        weather_root,
        path,
        is_snow_model(path),
        &mut state.textures,
    );
}

/// Despawns both precipitation roots and clears the active model path.
fn clear_roots(assets: &mut PrecipitationAssets, state: &mut PrecipitationState) {
    if let Some(root) = state.current.take() {
        despawn_root(assets, root);
    }

    if let Some(root) = state.previous.take() {
        despawn_root(assets, root);
    }

    state.active_path = None;
}

/// Returns a weather record's precipitation model path when it is non-empty.
fn model_path(weather: &Weather) -> Option<&str> {
    let path = weather
        .precipitation_model
        .as_deref()?
        .trim_end_matches('\0');

    (!path.is_empty()).then_some(path)
}

/// Returns the camera up direction in game axes.
fn camera_up(camera: &Query<&Transform, With<PlayerCamera>>) -> [f32; 3] {
    camera.single().ok().map_or([0.0, 0.0, 1.0], |transform| {
        let up = transform.rotation * Vec3::Y;

        from_bevy([up.x, up.y, up.z])
    })
}

/// Writes time, camera up and active particle count to one root's materials.
fn apply_materials(
    materials: &mut Assets<PrecipitationMaterial>,
    root: &PrecipitationRoot,
    factor: f32,
    seconds: f32,
    camera_up: [f32; 3],
) {
    for visual in &root.systems {
        let active = active_particles(visual.particle_count, factor);

        if let Some(mut material) = materials.get_mut(&visual.material) {
            material.set_time(seconds);
            material.set_camera_up(camera_up);
            material.set_active_particles(active);
        }
    }
}

/// Applies one visibility value to a precipitation root.
fn set_root_visibility(
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
    entity: Entity,
    visible: bool,
) {
    if let Ok(mut value) = visibility.get_mut(entity) {
        *value = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// Whether the camera sits below the relevant water surface.
///
/// The runtime cell state does not expose a water height yet; retail hides
/// precipitation roots when the camera is below the player's relevant water
/// height. This hook stays false until water-height state exists.
fn camera_underwater(_session: &Session) -> bool {
    false
}
