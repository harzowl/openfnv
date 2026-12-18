//! OpenFNV-owned data directory and save location.

use std::path::{Path, PathBuf};

use bevy::prelude::*;

/// The OpenFNV-owned data directory.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct DataDirectory {
    /// Root directory for logs, saves and trace reports.
    path: PathBuf,
}

impl DataDirectory {
    /// Wraps the configured OpenFNV data directory.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Returns the data directory root.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the normal save directory under the data directory.
    #[must_use]
    pub fn saves_directory(&self) -> PathBuf {
        openfnv_save::saves_directory(&self.path)
    }

    /// Returns the directory for F12 screenshots.
    #[must_use]
    pub fn screenshot_directory(&self) -> PathBuf {
        self.path.join("screenshots")
    }
}
