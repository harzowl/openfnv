//! Deferred world load consumed when the title menu starts or loads a game.

use bevy::prelude::Resource;
use openfnv_core::FormId;
use openfnv_game::{Session, SessionError, StartupWorld};

/// Eagerly loaded world waiting for New Game or Load to create a session.
#[derive(Resource, Default)]
pub struct PendingWorld {
    /// Startup world consumed by the first session start.
    startup: Option<StartupWorld>,
}

impl PendingWorld {
    /// Wraps one loaded startup world.
    #[must_use]
    pub fn new(startup: StartupWorld) -> Self {
        Self {
            startup: Some(startup),
        }
    }

    /// Returns whether a world load is still available.
    #[must_use]
    pub const fn is_ready(&self) -> bool {
        self.startup.is_some()
    }

    /// Consumes the loaded world and starts a session at the requested cell.
    ///
    /// Returns [`SessionError::MissingCell`] when no startup world remains, so
    /// callers can report one failed start without panicking.
    pub fn start_session(
        &mut self,
        cell: FormId,
        cell_radius: i32,
    ) -> Result<Session, SessionError> {
        let startup = self
            .startup
            .take()
            .ok_or(SessionError::MissingCell { cell })?;

        startup.start_session(cell, cell_radius)
    }
}
