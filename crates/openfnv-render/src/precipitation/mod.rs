//! Weather precipitation model lifecycle, blending and visibility.

mod blend;
pub(crate) mod geometry;
mod lifecycle;
mod material;
pub(crate) mod root;
mod scripted;
mod simulation;

pub(crate) use material::{PrecipitationMaterial, PrecipitationMaterialPlugin};

use std::collections::{BTreeMap, HashMap};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_core::{Direction, Position};
use openfnv_data::Weather;
use openfnv_formats_nif::PrecipitationTransform;
use openfnv_game::{ActiveActivator, Pose, Session};
use openfnv_world::WeatherFrame;

use self::blend::{active_particles, current_low_threshold, previous_high_for, transition_share};
use self::geometry::Random;
use self::lifecycle::{
    apply_root_materials, clear_roots, paths_changed, retire_previous, set_roots_visibility,
    sync_model,
};
use self::root::{PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, RootSpawn};
use self::scripted::{ScriptedFrame, ScriptedPrecipitation};
use self::simulation::FrameHistory;
use crate::SessionHost;
use crate::render::{GameAssets, PlayerCamera, SkyLookFrame, camera_axes, eye_position};
use crate::settings::RenderSettings;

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

    /// Hidden weather roots kept for model paths seen earlier.
    cached: BTreeMap<Vec<String>, PrecipitationRoot>,

    /// Precipitation model paths currently applied.
    active_paths: Vec<String>,

    /// Shared process random stream for geometry and particle spawns.
    random: Random,

    /// Recorded frame steps before new roots spawn.
    frame_history: FrameHistory,

    /// Roots for activator references enabled by quest scripts.
    scripted: ScriptedPrecipitation,
}

/// Inputs for one frame's root blending and visibility update.
struct FrameInputs {
    /// Session weather transition frame.
    frame: WeatherFrame,

    /// Current weather lower precipitation threshold, when present.
    current_low: Option<f32>,

    /// Previous weather upper threshold, or its floor when absent.
    previous_high: f32,

    /// Whether a previous weather record exists.
    has_previous_weather: bool,

    /// Current precipitation model paths, in spawn order.
    current_paths: Vec<String>,

    /// Script-enabled activator models and world poses.
    activators: Vec<ActiveActivator>,

    /// Camera eye in game axes for relative root placement.
    eye: Position,

    /// Camera right direction in game axes.
    camera_right: Direction,

    /// Camera up direction in game axes.
    camera_up: Direction,

    /// Camera forward direction in game axes.
    camera_forward: Direction,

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

    /// Per-frame resolved sky look from the host world state.
    pub(crate) sky_frame: Res<'w, SkyLookFrame>,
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

    let look = inputs.sky_frame.look_or_neutral();
    let frame_inputs = frame_inputs(session, &inputs, &camera, &pose, look);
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
fn frame_inputs(
    session: &Session,
    inputs: &PrecipitationInputs,
    camera: &Query<&Transform, (With<PlayerCamera>, Without<PrecipitationRootMarker>)>,
    pose: &Pose,
    look: &crate::sky::SkyLook,
) -> FrameInputs {
    let (camera_right, camera_up, camera_forward) = camera_basis(camera);
    let frame = session.weather_frame();
    let (current_low, previous_high, has_previous_weather, current_paths) =
        session.with_world(|world| {
            let current_weather = frame.current.and_then(|form| world.weather_data(form));
            let previous_weather = frame.previous.and_then(|form| world.weather_data(form));
            let current_low = current_weather.map(current_low_threshold);
            let previous_high = previous_high_for(previous_weather);
            let has_previous_weather = previous_weather.is_some();
            let current_paths = current_weather
                .and_then(model_path)
                .map(|path| vec![path.to_string()])
                .unwrap_or_default();

            (
                current_low,
                previous_high,
                has_previous_weather,
                current_paths,
            )
        });

    FrameInputs {
        frame,
        current_low,
        previous_high,
        has_previous_weather,
        current_paths,
        activators: session.active_weather_activators(),
        eye: eye_position(pose),
        camera_right,
        camera_up,
        camera_forward,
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
    inputs: FrameInputs,
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
    transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
) {
    sync_weather_roots(assets, state, weather_root, source, &inputs);
    sync_scripted(assets, state, weather_root, source, &inputs, transforms);

    let share = transition_share(inputs.frame.percent, inputs.has_previous_weather);
    retire_previous(assets, state, share);
    advance_time(state, inputs.delta);
    apply_root_materials(assets, state, &inputs, share);
    state.scripted.apply_materials(
        assets,
        state.time,
        inputs.delta,
        inputs.camera_right,
        inputs.camera_up,
        inputs.camera_forward,
    );
    set_roots_visibility(visibility, state, inputs.visible);
    state.frame_history.record(inputs.delta);
}

/// Switches the weather model root when the weather paths change.
fn sync_weather_roots(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    weather_root: Entity,
    source: Option<&openfnv_assets::AssetSource>,
    inputs: &FrameInputs,
) {
    if !paths_changed(&state.active_paths, &inputs.current_paths) {
        return;
    }

    let random = state.random.fork();
    let history = state.frame_history.clone();
    let path_refs: Vec<&str> = inputs.current_paths.iter().map(String::as_str).collect();
    let spawn = RootSpawn {
        paths: &path_refs,
        placement: PrecipitationTransform::IDENTITY,
        random: &random,
        history: &history,
    };
    sync_model(assets, source, weather_root, spawn, state);
}

/// Synchronizes scripted activator roots and their placements.
fn sync_scripted(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    weather_root: Entity,
    source: Option<&openfnv_assets::AssetSource>,
    inputs: &FrameInputs,
    transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
) {
    let PrecipitationState {
        scripted,
        textures,
        random,
        frame_history,
        ..
    } = state;

    scripted.sync(
        assets,
        ScriptedFrame {
            source,
            weather_root,
            activators: &inputs.activators,
            eye: inputs.eye,
            random,
            history: frame_history,
        },
        textures,
        transforms,
    );
}

/// Increments animation time while any active or cached root exists.
fn advance_time(state: &mut PrecipitationState, delta: f32) {
    if state.current.is_some()
        || state.previous.is_some()
        || !state.cached.is_empty()
        || state.scripted.has_roots()
    {
        state.time += delta;
    }
}

/// Returns a weather record's precipitation model path when it is non-empty.
fn model_path(weather: &Weather) -> Option<&str> {
    let path = weather
        .precipitation_model
        .as_deref()?
        .trim_end_matches('\0');

    (!path.is_empty()).then_some(path)
}

/// Returns the camera right, up and forward directions in game axes.
fn camera_basis(
    camera: &Query<&Transform, (With<PlayerCamera>, Without<PrecipitationRootMarker>)>,
) -> (Direction, Direction, Direction) {
    camera.single().ok().map_or(
        (
            Direction::new(1.0, 0.0, 0.0),
            Direction::new(0.0, 0.0, 1.0),
            Direction::new(0.0, 1.0, 0.0),
        ),
        |transform| camera_axes(transform.rotation),
    )
}

/// Writes time, camera basis and active particle count to one root's materials.
pub(crate) fn apply_materials(
    materials: &mut Assets<PrecipitationMaterial>,
    root: &PrecipitationRoot,
    factor: f32,
    seconds: f32,
    frame_seconds: f32,
    camera_right: Direction,
    camera_up: Direction,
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
pub(crate) fn set_root_visibility(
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
