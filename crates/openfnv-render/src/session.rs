//! The session resource shared with the host.

use std::path::PathBuf;

use bevy::prelude::Resource;
use openfnv_game::{Input, Pose, Session};

/// The app's session and input state.
#[derive(Resource, Default)]
pub struct SessionHost {
    /// The running session, when the world is loaded.
    pub session: Option<Session>,

    /// Input for the next frame.
    pub input: Input,

    /// Debug save path, when configured.
    pub save_path: Option<PathBuf>,
}

impl SessionHost {
    /// Starts with empty input and no debug save path.
    #[must_use]
    pub fn new(session: Session) -> Self {
        Self {
            session: Some(session),
            input: Input::default(),
            save_path: None,
        }
    }

    /// Returns the pose, or `None` before a world is loaded.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        self.session.as_ref()?.pose()
    }
}
