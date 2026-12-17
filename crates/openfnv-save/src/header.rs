//! Save metadata and play-time formatting.

use crate::codec::VERSION;
use crate::error::{Result, SaveError};

/// Save metadata shown in the pause menu and written to the file.
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl Header {
    /// Builds a header with the supported format version and formatted time.
    #[must_use]
    pub fn new(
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

    /// Returns the format version used by new saves.
    #[must_use]
    pub const fn format_version() -> u32 {
        VERSION
    }

    /// Validates the stored play time string.
    pub(crate) fn validate(&self) -> Result<()> {
        if parse_play_time(&self.play_time).is_none() {
            return Err(SaveError::malformed(0, "header play time is not hhh.mm.ss"));
        }

        if self.save_number == 0 {
            return Err(SaveError::malformed(0, "save number must be positive"));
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
