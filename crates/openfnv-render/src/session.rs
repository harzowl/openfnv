//! The session resource shared with the host.

use bevy::prelude::Resource;
use openfnv_core::FormId;
use openfnv_game::{Input, Pose, Session};

/// The app's session and input state.
#[derive(Resource, Default)]
pub struct SessionHost {
    /// The running session, when the world is loaded.
    pub session: Option<Session>,

    /// Input for the next frame.
    pub input: Input,

    /// Console-selected reference target set by `PickRefByID`.
    pub selected_reference: Option<FormId>,
}

impl SessionHost {
    /// Starts with empty input and no pending save path.
    #[must_use]
    pub fn new(session: Session) -> Self {
        Self {
            session: Some(session),
            input: Input::default(),
            selected_reference: None,
        }
    }

    /// Returns the pose, or `None` before a world is loaded.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        self.session.as_ref()?.pose()
    }

    /// Returns the console-selected reference, when one is selected.
    #[must_use]
    pub const fn selected_reference(&self) -> Option<FormId> {
        self.selected_reference
    }

    /// Selects a console reference target, or clears the selection.
    pub fn set_selected_reference(&mut self, reference: Option<FormId>) {
        self.selected_reference = reference;
    }
}
