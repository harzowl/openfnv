//! TEMPORARY: scripted camera route for the LOD benchmark.
//!
//! This is prototype code for the calibration harness. It moves the player
//! along a JSON route without touching physics or gameplay, takes screenshots
//! at fixed times, and exits. Remove it when the benchmark mode lands.

use std::path::Path;

use bevy::app::AppExit;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, PrimaryWindow};
use openfnv_engine::{GamePhysics, OpenFnvDataDirectory};
use openfnv_game::{Player, PlayerSet, WorldReady};
use serde::Deserialize;

/// How far above the player to start the ground probe.
const GROUND_PROBE_LIFT: f32 = 10_000.0;

/// One scripted camera route.
#[derive(Debug, Clone, Deserialize)]
pub struct BenchRoute {
    /// Ordered flight segments.
    #[serde(default)]
    pub segments: Vec<Segment>,

    /// Screenshots to take at absolute route times.
    #[serde(default)]
    pub shots: Vec<Shot>,

    /// Seconds to wait after the world is ready before the route starts.
    #[serde(default)]
    pub warmup: f32,

    /// Seconds to keep running after the last segment so the final shot lands.
    #[serde(default)]
    pub tail: f32,

    /// Window width in pixels.
    #[serde(default = "default_width")]
    pub width: u32,

    /// Window height in pixels.
    #[serde(default = "default_height")]
    pub height: u32,

    /// Whether to present with vsync.
    #[serde(default)]
    pub vsync: bool,

    /// Height above the ground, in game units.
    #[serde(default = "default_altitude")]
    pub altitude: f32,

    /// Whether the camera follows the ground with a raycast.
    #[serde(default)]
    pub ground_follow: bool,
}

/// One flight segment.
#[derive(Debug, Clone, Deserialize)]
pub struct Segment {
    /// Duration in seconds.
    pub seconds: f32,

    /// Yaw change in degrees per second.
    #[serde(default)]
    pub yaw_rate_degrees: f32,

    /// Absolute pitch in degrees.
    #[serde(default)]
    pub pitch_degrees: f32,

    /// Forward speed in game units per second.
    #[serde(default = "default_speed")]
    pub speed: f32,

    /// Vertical speed in game units per second.
    #[serde(default)]
    pub climb: f32,
}

/// One screenshot.
#[derive(Debug, Clone, Deserialize)]
pub struct Shot {
    /// Route time in seconds.
    pub at: f32,

    /// File stem. No separators are allowed.
    pub name: String,
}

fn default_speed() -> f32 {
    2500.0
}

fn default_width() -> u32 {
    2560
}

fn default_height() -> u32 {
    1440
}

fn default_altitude() -> f32 {
    500.0
}

/// Loads a route from a JSON file.
pub fn load(path: &Path) -> anyhow::Result<BenchRoute> {
    let text = std::fs::read_to_string(path)?;
    let route: BenchRoute = serde_json::from_str(&text)?;

    if route.segments.is_empty() {
        anyhow::bail!("bench route has no segments");
    }

    for shot in &route.shots {
        if shot.name.contains('/') || shot.name.contains('\\') || shot.name.contains("..") {
            anyhow::bail!("bench shot name is not a plain file stem: {}", shot.name);
        }
    }

    Ok(route)
}

/// Runs a scripted route and exits.
pub struct BenchPlugin {
    /// The route to run.
    pub route: BenchRoute,
}

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BenchState::new(self.route.clone()))
            .insert_resource(BenchWindow {
                width: self.route.width,
                height: self.route.height,
                vsync: self.route.vsync,
            })
            .add_systems(Startup, set_bench_window)
            .add_systems(Update, run_bench.before(PlayerSet::Camera));
    }
}

/// Window settings for the bench run.
#[derive(Resource)]
struct BenchWindow {
    width: u32,
    height: u32,
    vsync: bool,
}

fn set_bench_window(setup: Res<BenchWindow>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };

    window
        .resolution
        .set(setup.width as f32, setup.height as f32);
    window.present_mode = if setup.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };
}

/// Mutable progress through the route.
#[derive(Resource)]
struct BenchState {
    segments: Vec<Segment>,
    shots: Vec<Shot>,
    total: f32,
    warmup_left: f32,
    tail_left: f32,
    elapsed: f32,
    shot: usize,
    running: bool,
    finished: bool,
    hover: f32,
    altitude: f32,
    origin: Option<Vec3>,
    ground_follow: bool,
}

impl BenchState {
    fn new(route: BenchRoute) -> Self {
        let total: f32 = route.segments.iter().map(|segment| segment.seconds).sum();

        Self {
            segments: route.segments,
            shots: route.shots,
            total,
            warmup_left: route.warmup,
            tail_left: if route.tail > 0.0 { route.tail } else { 2.0 },
            elapsed: 0.0,
            shot: 0,
            running: false,
            finished: false,
            hover: 0.0,
            altitude: route.altitude,
            origin: None,
            ground_follow: route.ground_follow,
        }
    }
}

fn segment_at(segments: &[Segment], elapsed: f32) -> Option<&Segment> {
    let mut start = 0.0;

    for segment in segments {
        if elapsed < start + segment.seconds {
            return Some(segment);
        }

        start += segment.seconds;
    }

    None
}

#[derive(SystemParam)]
struct BenchContext<'w, 's> {
    time: Res<'w, Time>,
    ready: Res<'w, WorldReady>,
    physics: Res<'w, GamePhysics>,
    data: Option<Res<'w, OpenFnvDataDirectory>>,
    commands: Commands<'w, 's>,
    exit: MessageWriter<'w, AppExit>,
}

fn run_bench(
    mut context: BenchContext,
    mut state: ResMut<BenchState>,
    mut players: Query<&mut Player>,
) {
    if state.finished {
        return;
    }

    let delta = context.time.delta_secs();

    if !state.running && !begin_route(&mut context, &mut state, delta) {
        return;
    }

    if state.elapsed >= state.total {
        finish_route(&mut context, &mut state, delta);

        return;
    }

    advance_route(&mut context, &mut state, &mut players, delta);
}

fn begin_route(context: &mut BenchContext, state: &mut BenchState, delta: f32) -> bool {
    if !context.ready.ready {
        return false;
    }

    state.warmup_left -= delta;

    if state.warmup_left > 0.0 {
        return false;
    }

    state.running = true;
    tracing::info_span!("bench_route_start").in_scope(|| {});

    true
}

fn finish_route(context: &mut BenchContext, state: &mut BenchState, delta: f32) {
    state.tail_left -= delta;

    if state.tail_left > 0.0 {
        return;
    }

    state.finished = true;
    tracing::info_span!("bench_route_end").in_scope(|| {});
    context.exit.write(AppExit::Success);
}

fn advance_route(
    context: &mut BenchContext,
    state: &mut BenchState,
    players: &mut Query<&mut Player>,
    delta: f32,
) {
    let Some(segment) = segment_at(&state.segments, state.elapsed) else {
        return;
    };
    let Ok(mut player) = players.single_mut() else {
        return;
    };

    let forward = move_player(&mut player, segment, delta);
    let origin = *state.origin.get_or_insert(player.position);

    player.position += forward * segment.speed * delta;
    state.hover += segment.climb * delta;

    if state.ground_follow {
        follow_ground(context, &mut player, state.altitude + state.hover);
    } else {
        player.position.y = origin.y + state.altitude + state.hover;
    }

    state.elapsed += delta;

    emit_shots(context, state);
}

fn follow_ground(context: &BenchContext, player: &mut Player, height: f32) {
    let origin = Vec3::new(
        player.position.x,
        player.position.y + GROUND_PROBE_LIFT,
        player.position.z,
    );

    let Some(distance) = context.physics.cast_ray(
        origin,
        Vec3::NEG_Y,
        GROUND_PROBE_LIFT * 2.0,
        Some(player.collider),
    ) else {
        return;
    };

    player.position.y = origin.y - distance + height;
}

fn move_player(player: &mut Player, segment: &Segment, delta: f32) -> Vec3 {
    player.flying = true;
    player.grounded = false;
    player.vertical_velocity = 0.0;
    player.yaw = (player.yaw + segment.yaw_rate_degrees.to_radians() * delta)
        .rem_euclid(std::f32::consts::TAU);
    player.pitch = segment.pitch_degrees.to_radians();

    let (sin_yaw, cos_yaw) = player.yaw.sin_cos();

    Vec3::new(-sin_yaw, 0.0, -cos_yaw)
}

fn emit_shots(context: &mut BenchContext, state: &mut BenchState) {
    while let Some(shot) = state.shots.get(state.shot) {
        if state.elapsed < shot.at {
            break;
        }

        take_shot(&mut context.commands, context.data.as_deref(), &shot.name);
        state.shot += 1;
    }
}

fn take_shot(commands: &mut Commands, data: Option<&OpenFnvDataDirectory>, name: &str) {
    let Some(data) = data else {
        return;
    };
    let directory = data.path.join("screenshots");

    if let Err(error) = std::fs::create_dir_all(&directory) {
        warn!(%error, "could not create the screenshot directory");

        return;
    }

    let path = directory.join(format!("{name}.png"));
    info!(path = %path.display(), "bench screenshot");

    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
}
