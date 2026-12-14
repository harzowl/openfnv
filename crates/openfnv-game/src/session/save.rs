//! Debug save and load for the session.

use openfnv_save::State;

use crate::error::{Result, SessionError};

use super::Session;

impl Session {
    /// Writes a debug save.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let pose = self.pose().ok_or(SessionError::MissingPose)?;

        openfnv_save::write_state(
            path,
            State {
                cell: pose.cell,
                transform: pose.transform,
            },
        )?;

        Ok(())
    }

    /// Restores a debug save that belongs to this cell.
    pub fn load(&mut self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let state = openfnv_save::read_state(path)?;

        if state.cell != self.cell_id {
            return Err(SessionError::WrongCell {
                saved: state.cell,
                current: self.cell_id,
            });
        }

        self.physics
            .teleport_character(&mut self.character, state.transform.position.to_array());
        self.rotation = state.transform.rotation;

        Ok(())
    }
}
