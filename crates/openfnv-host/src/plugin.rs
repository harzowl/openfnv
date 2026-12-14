//! The Bevy plugin that forwards input and frames to the session.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::log::warn;
use bevy::prelude::*;
use openfnv_core::FormId;
use openfnv_render::{ColliderCache, static_colliders_around_cached};
use openfnv_world::DEFAULT_CELL_RADIUS;

use crate::GameAssets;
use crate::SessionHost;
use crate::debug;
use crate::input::{look_rotation, map_input};

/// Adds the session resources and systems.
pub struct OpenFnvSessionPlugin;

impl Plugin for OpenFnvSessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionHost>()
            .init_resource::<CollisionCell>()
            .init_resource::<ColliderCache>()
            .init_resource::<debug::DebugOverlay>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_systems(Startup, debug::setup)
            .add_systems(
                Update,
                (
                    read_input,
                    debug_save,
                    step_session,
                    refresh_collision,
                    debug::toggle,
                    debug::update,
                )
                    .chain(),
            );
    }
}

/// Reads the keyboard and accumulated mouse motion into the session input.
fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut host: ResMut<SessionHost>,
) {
    host.input = map_input(&keys);
    host.input.look = look_rotation(motion.delta);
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

/// Advances the session by the frame delta.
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

/// The cell whose static colliders are loaded.
#[derive(Resource, Default)]
struct CollisionCell {
    /// Current cell FormID.
    cell: Option<FormId>,
}

/// Rebuilds terrain and static collision when the player enters a new cell.
fn refresh_collision(
    mut host: ResMut<SessionHost>,
    assets: Option<Res<GameAssets>>,
    mut current: ResMut<CollisionCell>,
    mut cache: ResMut<ColliderCache>,
) {
    let Some(assets) = assets else {
        return;
    };
    let Some(session) = host.session.as_mut() else {
        return;
    };
    let Some(pose) = session.pose() else {
        return;
    };

    if current.cell == Some(pose.cell) {
        return;
    }

    let span = tracing::trace_span!(
        "refresh_collision",
        cell = pose.cell.raw(),
        colliders = tracing::field::Empty
    );
    let _enter = span.enter();

    current.cell = Some(pose.cell);
    session.reset_static_collision();

    let colliders = static_colliders_around_cached(
        &mut cache,
        session.world(),
        session.cell(),
        DEFAULT_CELL_RADIUS,
        &assets.source,
    );
    span.record("colliders", colliders.len());
    tracing::info!(
        cell = pose.cell.raw(),
        colliders = colliders.len(),
        "collision ready"
    );

    for collider in colliders {
        match collider {
            openfnv_render::StaticCollider::Hull { vertices } => {
                session.add_static_hull(&vertices);
            }
            openfnv_render::StaticCollider::Trimesh { vertices, indices } => {
                session.add_static_trimesh(&vertices, &indices);
            }
        }
    }
}
