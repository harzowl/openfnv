//! The `.fos` header block and play-time formatting.

use crate::container::VERSION;
use crate::error::{Result, SaveError};
use crate::pipe::{PipeReader, PipeWriter};
use crate::{SCREENSHOT_HEIGHT, SCREENSHOT_WIDTH};

/// Fixed language field size after the header version.
const LANGUAGE_LEN: usize = 64;

/// The pipe header at the start of every save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Container version, `0x30` for the supported game.
    pub version: u32,

    /// Language name, upper-case ASCII.
    pub language: String,

    /// Screenshot width in pixels.
    pub screenshot_width: u32,

    /// Screenshot height in pixels.
    pub screenshot_height: u32,

    /// Save number shown in the generated file name and save list.
    pub save_number: u32,

    /// Player full name.
    pub player_name: String,

    /// Karma title shown in the load menu.
    pub karma_title: String,

    /// Player level.
    pub level: u32,

    /// Place shown in the load menu.
    pub location: String,

    /// Display play time as `hhh.mm.ss`.
    pub play_time: String,
}

impl Header {
    /// Builds a header with the supported version, English language, default
    /// screenshot size and empty karma title.
    #[must_use]
    pub fn new(
        save_number: u32,
        player_name: impl Into<String>,
        location: impl Into<String>,
        play_time_seconds: u32,
    ) -> Self {
        Self {
            version: VERSION,
            language: "ENGLISH".to_string(),
            screenshot_width: SCREENSHOT_WIDTH,
            screenshot_height: SCREENSHOT_HEIGHT,
            save_number,
            player_name: player_name.into(),
            karma_title: String::new(),
            level: 1,
            location: location.into(),
            play_time: format_play_time(play_time_seconds),
        }
    }

    /// Serializes the header to its pipe buffer.
    pub(crate) fn to_pipe(&self) -> Result<Vec<u8>> {
        if self.language.len() > LANGUAGE_LEN {
            return Err(SaveError::malformed(
                0,
                "header language is longer than 64 bytes",
            ));
        }

        let mut pipe = PipeWriter::new();

        pipe.u32(self.version);

        let mut language = [0u8; LANGUAGE_LEN];
        language[..self.language.len()].copy_from_slice(self.language.as_bytes());
        pipe.bytes(&language)
            .u32(self.screenshot_width)
            .u32(self.screenshot_height)
            .u32(self.save_number)
            .wstr(&self.player_name)
            .wstr(&self.karma_title)
            .u32(self.level)
            .wstr(&self.location)
            .wstr(&self.play_time);

        Ok(pipe.finish())
    }

    /// Parses a header pipe buffer and requires it to end cleanly.
    pub(crate) fn from_pipe(data: &[u8], base: usize) -> Result<Self> {
        let mut pipe = PipeReader::new(data, base);
        let version = pipe.u32()?;
        let language_bytes = pipe.bytes(LANGUAGE_LEN)?;
        let language = decode_language(language_bytes);
        let screenshot_width = pipe.u32()?;
        let screenshot_height = pipe.u32()?;
        let save_number = pipe.u32()?;
        let player_name = pipe.wstr()?;
        let karma_title = pipe.wstr()?;
        let level = pipe.u32()?;
        let location = pipe.wstr()?;
        let play_time = pipe.wstr()?;
        pipe.finish("header")?;

        Ok(Self {
            version,
            language,
            screenshot_width,
            screenshot_height,
            save_number,
            player_name,
            karma_title,
            level,
            location,
            play_time,
        })
    }
}

/// Decodes the NUL-padded language field.
fn decode_language(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// Formats seconds as the three-digit header play time `hhh.mm.ss`.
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
