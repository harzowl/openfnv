//! The Bevy plugin that forwards input and frames to the session.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::log::warn;
use bevy::prelude::*;

use crate::input::{look_rotation, map_input};
use crate::session::SessionHost;

/// Adds the session resources and systems.
pub struct OpenFnvSessionPlugin;

impl Plugin for OpenFnvSessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionHost>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_systems(Update, (read_input, debug_save, step_session).chain());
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

    session.step(frame, time.delta_secs());
    input.jump = false;
}
