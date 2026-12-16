//! Weather precipitation model lifecycle, blending and visibility.

mod blend;
pub(crate) mod geometry;
mod material;
pub(crate) mod root;
mod scripted;

pub(crate) use material::{PrecipitationMaterial, PrecipitationMaterialPlugin};

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_data::Weather;
use openfnv_formats_nif::{PrecipitationTransform, is_snow_model};
use openfnv_game::{ActiveActivator, Pose, Session};
use openfnv_world::WeatherFrame;

use self::blend::{
    active_particles, current_factor, current_low_threshold, previous_factor, previous_high_for,
    transition_share,
};
use self::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, despawn_root, spawn_root,
};
use self::scripted::{ScriptedFrame, ScriptedPrecipitation};
use crate::SessionHost;
use crate::render::{GameAssets, PlayerCamera, active_look, eye_position};
use crate::scene::assets::from_bevy;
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

    /// Precipitation model paths currently applied.
    active_paths: Vec<String>,

    /// Roots for activator references enabled by quest scripts.
    scripted: ScriptedPrecipitation,
}

/// Inputs for one frame's root blending and visibility update.
struct FrameInputs<'a> {
    /// Session weather transition frame.
    frame: WeatherFrame,

    /// Current weather record, when present.
    current_weather: Option<&'a Weather>,

    /// Previous weather record, when present.
    previous_weather: Option<&'a Weather>,

    /// Current precipitation model paths, in spawn order.
    current_paths: Vec<&'a str>,

    /// Script-enabled activator models and world poses.
    activators: Vec<ActiveActivator>,

    /// Camera eye in game axes for relative root placement.
    eye: [f32; 3],

    /// Camera right direction in game axes.
    camera_right: [f32; 3],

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
    camera: Query<&Transform, (With<PlayerCamera>, Without<PrecipitationRootMarker>)>,
    mut visibility: Query<&mut Visibility, With<PrecipitationRootMarker>>,
    mut transforms: Query<&mut Transform, With<PrecipitationRootMarker>>,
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
    let Some(pose) = host.pose() else {
        clear_roots(&mut assets, &mut state);
        return;
    };

    let frame_inputs = frame_inputs(host, session, &inputs, &camera, &pose);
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
        &mut transforms,
    );
}

/// Resolves one frame's precipitation model, camera basis and placement.
fn frame_inputs<'a>(
    host: &'a SessionHost,
    session: &'a Session,
    inputs: &PrecipitationInputs,
    camera: &Query<&Transform, (With<PlayerCamera>, Without<PrecipitationRootMarker>)>,
    pose: &Pose,
) -> FrameInputs<'a> {
    let look = active_look(host).unwrap_or_else(SkyLook::neutral);
    let (camera_right, camera_up) = camera_basis(camera);
    let frame = session.weather_frame();
    let world = session.world();
    let current_weather = frame.current.and_then(|form| world.weather_data(form));
    let previous_weather = frame.previous.and_then(|form| world.weather_data(form));
    let current_paths = current_weather.and_then(model_path).into_iter().collect();

    FrameInputs {
        frame,
        current_weather,
        previous_weather,
        current_paths,
        activators: session.active_weather_activators(),
        eye: eye_position(pose),
        camera_right,
        camera_up,
        delta: inputs.time.delta_secs(),
        visible: look.precipitation_visible && !session.is_underwater(),
    }
}

/// Applies model switches, transition blending and visibility to both roots.
fn update_roots(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    weather_root: Entity,
    source: Option<&openfnv_assets::AssetSource>,
    inputs: FrameInputs<'_>,
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
    transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
) {
    if paths_changed(&state.active_paths, &inputs.current_paths) {
        sync_model(
            assets,
            source,
            weather_root,
            &inputs.current_paths,
            PrecipitationTransform::IDENTITY,
            state,
        );
    }

    {
        let PrecipitationState {
            scripted, textures, ..
        } = state;
        scripted.sync(
            assets,
            ScriptedFrame {
                source,
                weather_root,
                activators: &inputs.activators,
                eye: inputs.eye,
            },
            textures,
            transforms,
        );
    }

    let share = transition_share(inputs.frame.percent, inputs.previous_weather.is_some());
    retire_previous(assets, state, share);

    if state.current.is_some() || state.previous.is_some() || state.scripted.has_roots() {
        state.time += inputs.delta;
    }

    apply_root_materials(assets, state, &inputs, share);
    state.scripted.apply_materials(
        &mut assets.materials,
        state.time,
        inputs.delta,
        inputs.camera_right,
        inputs.camera_up,
    );
    set_roots_visibility(visibility, state, inputs.visible);
}

/// Despawns the fading previous root once the transition finishes.
fn retire_previous(assets: &mut PrecipitationAssets, state: &mut PrecipitationState, share: f32) {
    if share >= 1.0
        && let Some(old) = state.previous.take()
    {
        despawn_root(assets, old);
    }
}

/// Applies blend factors, time and camera basis to both root materials.
fn apply_root_materials(
    assets: &mut PrecipitationAssets,
    state: &PrecipitationState,
    inputs: &FrameInputs<'_>,
    share: f32,
) {
    let low = inputs.current_weather.map_or(0.0, current_low_threshold);
    let high = previous_high_for(inputs.previous_weather);
    let current = current_factor(share, low);
    let previous = previous_factor(share, high);

    for (root, factor) in [
        (state.current.as_ref(), current),
        (state.previous.as_ref(), previous),
    ] {
        if let Some(root) = root {
            apply_materials(
                &mut assets.materials,
                root,
                factor,
                state.time,
                inputs.delta,
                inputs.camera_right,
                inputs.camera_up,
            );
        }
    }
}

/// Applies one visibility value to both precipitation roots.
fn set_roots_visibility(
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
    state: &PrecipitationState,
    visible: bool,
) {
    for root in state
        .current
        .as_ref()
        .into_iter()
        .chain(state.previous.as_ref())
        .chain(state.scripted.roots())
    {
        set_root_visibility(visibility, root.entity, visible);
    }
}

/// Returns whether the active model paths differ from the current paths.
fn paths_changed(active: &[String], current: &[&str]) -> bool {
    active.len() != current.len()
        || active
            .iter()
            .zip(current)
            .any(|(active, current)| active != current)
}

/// Replaces the current model root when the weather model paths change.
fn sync_model(
    assets: &mut PrecipitationAssets,
    source: Option<&openfnv_assets::AssetSource>,
    weather_root: Entity,
    paths: &[&str],
    root_placement: PrecipitationTransform,
    state: &mut PrecipitationState,
) {
    if let Some(old_current) = state.current.take() {
        if let Some(old_previous) = state.previous.take() {
            despawn_root(assets, old_previous);
        }

        state.previous = Some(old_current);
    }

    state.active_paths = paths.iter().map(|path| (*path).to_string()).collect();

    let Some(source) = source else {
        return;
    };

    state.current = spawn_root(
        assets,
        source,
        weather_root,
        paths,
        is_snow_model(paths.first().copied().unwrap_or_default()),
        root_placement,
        &mut state.textures,
    );
}

/// Despawns both precipitation roots and clears the active model paths.
fn clear_roots(assets: &mut PrecipitationAssets, state: &mut PrecipitationState) {
    if let Some(root) = state.current.take() {
        despawn_root(assets, root);
    }

    if let Some(root) = state.previous.take() {
        despawn_root(assets, root);
    }

    state.scripted.clear(assets);
    state.active_paths.clear();
}

/// Returns a weather record's precipitation model path when it is non-empty.
fn model_path(weather: &Weather) -> Option<&str> {
    let path = weather
        .precipitation_model
        .as_deref()?
        .trim_end_matches('\0');

    (!path.is_empty()).then_some(path)
}

/// Returns the camera right and up directions in game axes.
fn camera_basis(
    camera: &Query<&Transform, (With<PlayerCamera>, Without<PrecipitationRootMarker>)>,
) -> ([f32; 3], [f32; 3]) {
    camera
        .single()
        .ok()
        .map_or(([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), |transform| {
            let right = transform.rotation * Vec3::X;
            let up = transform.rotation * Vec3::Y;

            (
                from_bevy([right.x, right.y, right.z]),
                from_bevy([up.x, up.y, up.z]),
            )
        })
}

/// Writes time, camera basis and active particle count to one root's materials.
pub(crate) fn apply_materials(
    materials: &mut Assets<PrecipitationMaterial>,
    root: &PrecipitationRoot,
    factor: f32,
    seconds: f32,
    frame_seconds: f32,
    camera_right: [f32; 3],
    camera_up: [f32; 3],
) {
    for visual in &root.systems {
        let active = active_particles(visual.particle_count, factor);

        if let Some(mut material) = materials.get_mut(&visual.material) {
            material.set_time(seconds);
            material.set_frame_seconds(frame_seconds);
            material.set_camera_basis(camera_right, camera_up);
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
