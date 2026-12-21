//! Save metadata and play-time formatting.

use serde::{Deserialize, Serialize};

use crate::error::{Result, SaveError};

/// Maximum bytes allowed in one header text field.
///
/// The save metadata reader reads a bounded prefix, so header strings must stay
/// within a documented bound.
const MAX_HEADER_TEXT_BYTES: usize = 1024;

/// Save metadata shown in the pause menu and written to the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    /// Save slot number shown in the save list.
    pub save_number: u32,

    /// Player full name.
    pub player_name: String,

    /// Place shown in the save list.
    pub location: String,

    /// Display play time as `hhh.mm.ss`.
    pub play_time: String,
}

#[bon::bon]
impl Header {
    /// Builds a header with the supported format version and formatted time.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn create(
        save_number: u32,
        player_name: impl Into<String>,
        location: impl Into<String>,
        play_time_seconds: u32,
    ) -> Self {
        Self {
            save_number,
            player_name: player_name.into(),
            location: location.into(),
            play_time: format_play_time(play_time_seconds),
        }
    }

    /// Validates the stored play time string.
    pub(crate) fn validate(&self) -> Result<()> {
        if parse_play_time(&self.play_time).is_none() {
            return Err(SaveError::malformed("header play time is not hhh.mm.ss"));
        }

        if self.save_number == 0 {
            return Err(SaveError::malformed("save number must be positive"));
        }

        if self.player_name.len() > MAX_HEADER_TEXT_BYTES
            || self.location.len() > MAX_HEADER_TEXT_BYTES
        {
            return Err(SaveError::malformed("header text exceeds the size limit"));
        }

        Ok(())
    }
}

/// Formats seconds as the header play time `hhh.mm.ss`.
#[must_use]
pub fn format_play_time(seconds: u32) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    format!("{hours:03}.{minutes:02}.{seconds:02}")
}

/// Parses a `hhh.mm.ss` header play time back into seconds.
#[must_use]
pub fn parse_play_time(value: &str) -> Option<u32> {
    let mut parts = value.split('.');
    let hours: u32 = parts.next()?.parse().ok()?;
    let minutes: u32 = parts.next()?.parse().ok()?;
    let seconds: u32 = parts.next()?.parse().ok()?;

    if parts.next().is_some() || minutes >= 60 || seconds >= 60 {
        return None;
    }

    hours
        .checked_mul(3600)?
        .checked_add(minutes * 60)?
        .checked_add(seconds)
}

/// Formats seconds for a generated file name with two-digit minimum hours.
pub(crate) fn format_file_play_time(seconds: u32) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    format!("{hours:02}.{minutes:02}.{seconds:02}")
}
