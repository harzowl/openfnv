//! Save directory layout, generated file names and save listing.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::{Result, SaveError};
use crate::header::{Header, format_file_play_time, parse_play_time};

/// Directory holding OpenFNV saves below the configured data directory.
const SAVE_DIRECTORY: &str = "saves";

/// File extension for OpenFNV saves.
pub(crate) const EXTENSION: &str = "ofsave";

/// Maximum generated file name length before the extension.
const MAX_STEM_CHARS: usize = 255;

/// Characters replaced in generated file names.
const SCRUB_CHARS: &str = "/\\:*?<>|";

/// One OpenFNV save file found in the save directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveEntry {
    /// Full path to the file.
    pub path: PathBuf,

    /// Parsed header, or `None` when the file is corrupt.
    pub header: Option<Header>,

    /// Filesystem modification time used for newest-first ordering.
    pub modified: Option<SystemTime>,
}

/// Returns the normal save directory under an OpenFNV data directory.
#[must_use]
pub fn saves_directory(data_dir: &Path) -> PathBuf {
    data_dir.join(SAVE_DIRECTORY)
}

/// Scrubs a generated save name so it is safe on common filesystems.
#[must_use]
pub fn scrubbed_name(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for character in value.chars() {
        let replacement = if character == '"' {
            '\''
        } else if !('0'..='z').contains(&character) || SCRUB_CHARS.contains(character) {
            ' '
        } else {
            character
        };

        out.push(replacement);
    }

    out.chars().take(MAX_STEM_CHARS).collect()
}

impl Header {
    /// Builds the generated OpenFNV save file name from a save header.
    #[must_use]
    pub fn file_name(&self) -> String {
        let seconds = parse_play_time(&self.play_time).unwrap_or(0);
        let play_time = format_file_play_time(seconds);
        let stem = format!(
            "Save {} - {}, {}, {}",
            self.save_number, self.player_name, self.location, play_time
        );

        format!("{}.{EXTENSION}", scrubbed_name(&stem))
    }
}

/// Returns the sibling backup path used when replacing an existing save.
///
/// The backup keeps the full original file name and appends `.bak`, so
/// `foo.ofsave` rotates to `foo.ofsave.bak` before the new save is renamed in.
#[must_use]
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(".bak");

    path.with_file_name(name)
}

/// Returns the next numbered save slot after the listed saves.
#[must_use]
pub fn next_save_number(entries: &[SaveEntry]) -> u32 {
    entries
        .iter()
        .filter_map(|entry| entry.header.as_ref().map(|header| header.save_number))
        .max()
        .unwrap_or(0)
        .saturating_add(1)
}

impl SaveEntry {
    /// Lists readable and corrupt OpenFNV saves newest first.
    pub fn list(directory: &Path) -> Result<Vec<Self>> {
        let read_dir = match std::fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => {
                return Err(SaveError::Io {
                    path: directory.to_path_buf(),
                    source,
                });
            }
        };
        let mut entries = Vec::new();

        for entry in read_dir {
            let entry = entry.map_err(|source| SaveError::Io {
                path: directory.to_path_buf(),
                source,
            })?;
            let path = entry.path();

            if !is_save_file(&path) || !path.is_file() {
                continue;
            }

            let modified = entry.metadata().ok().and_then(|meta| meta.modified().ok());
            let header = Header::read_from(&path).ok();

            entries.push(Self {
                path,
                header,
                modified,
            });
        }

        sort_saves(&mut entries);

        Ok(entries)
    }
}

/// Sorts saves newest first with a deterministic filename tie-break.
pub fn sort_saves(entries: &mut [SaveEntry]) {
    entries.sort_by(|left, right| {
        right
            .modified
            .cmp(&left.modified)
            .then_with(|| right.path.file_name().cmp(&left.path.file_name()))
    });
}

/// Returns whether a path has the OpenFNV save extension, ignoring case.
fn is_save_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
}
