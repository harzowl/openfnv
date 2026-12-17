//! Background save metadata scanning and cached directory snapshots.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use openfnv_core::{CancelToken, JobOutcome, JobService};
use openfnv_save::{Header, SaveEntry, list_saves};

use crate::menu::StartMenu;

/// Bound on queued save-list scan responses.
const RESPONSE_QUEUE: usize = 2;

/// Automatic retries allowed for a failed save directory scan.
const MAX_RETRIES: u32 = 1;

/// Typed failure reported by the background save scanner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaveCatalogError {
    /// User-readable reason the directory scan failed.
    message: String,
}

impl std::fmt::Display for SaveCatalogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SaveCatalogError {}

/// Shared background scanner and cached save-list snapshot.
#[derive(Resource)]
pub(crate) struct SaveCatalog {
    /// Named scanner worker; absent only when thread creation failed.
    jobs: Option<JobService<PathBuf, PathBuf, Vec<SaveEntry>, SaveCatalogError>>,

    /// Directory currently queued or running, used to coalesce requests.
    requested: Option<PathBuf>,

    /// Directory whose entries are currently cached.
    cached_path: Option<PathBuf>,

    /// Cached save entries from the last successful scan.
    cached_entries: Vec<SaveEntry>,

    /// Most recent scan failure, kept for status diagnostics.
    last_error: Option<String>,
}

impl Default for SaveCatalog {
    fn default() -> Self {
        let mut catalog = Self {
            jobs: None,
            requested: None,
            cached_path: None,
            cached_entries: Vec::new(),
            last_error: None,
        };

        match JobService::new(
            "openfnv-save-scan",
            RESPONSE_QUEUE,
            MAX_RETRIES,
            |directory: &PathBuf, _cancel: &CancelToken| match list_saves(directory) {
                Ok(entries) => JobOutcome::Completed { value: entries },
                Err(error) => JobOutcome::Failed {
                    error: SaveCatalogError {
                        message: error.to_string(),
                    },
                },
            },
        ) {
            Ok(jobs) => catalog.jobs = Some(jobs),
            Err(error) => {
                catalog.last_error = Some(error.to_string());
                tracing::error!(%error, "save scanner worker failed to start");
            }
        }

        catalog
    }
}

impl SaveCatalog {
    /// Queues one directory scan unless the same directory is already in flight.
    pub(crate) fn request(&mut self, directory: &Path) {
        let Some(jobs) = self.jobs.as_mut() else {
            return;
        };
        let path = directory.to_path_buf();

        if self.requested.as_ref() == Some(&path) {
            return;
        }

        if jobs.submit(path.clone(), path.clone()) {
            self.requested = Some(path);
        }
    }

    /// Records a save written by this process before the next background scan.
    ///
    /// Keeps the menu immediately consistent with the new file while the
    /// worker still rescans the directory to observe external changes.
    pub(crate) fn record_saved(&mut self, directory: &Path, path: PathBuf, header: Header) {
        if self.cached_path.as_deref() != Some(directory) {
            self.cached_path = Some(directory.to_path_buf());
            self.cached_entries.clear();
        }

        self.requested = None;

        let modified = std::fs::metadata(&path)
            .ok()
            .and_then(|meta| meta.modified().ok());
        let entry = SaveEntry {
            path,
            header: Some(header),
            modified,
        };

        self.cached_entries
            .retain(|existing| existing.path != entry.path);
        self.cached_entries.push(entry);
        openfnv_save::sort_saves(&mut self.cached_entries);
    }

    /// Returns the cached entries for a directory when one is available.
    #[must_use]
    pub(crate) fn cached_entries(&self, directory: &Path) -> Option<&[SaveEntry]> {
        (self.cached_path.as_deref() == Some(directory)).then_some(self.cached_entries.as_slice())
    }

    /// Polls one completed scan and updates the cache.
    pub(crate) fn poll(&mut self) -> Option<(PathBuf, Vec<SaveEntry>)> {
        let response = self.jobs.as_mut()?.poll()?;
        self.requested = None;

        match response.result {
            Ok(entries) => {
                if self.cached_path.as_ref() != Some(&response.key)
                    || self.cached_entries != entries
                {
                    self.cached_path = Some(response.key.clone());
                    self.cached_entries = entries.clone();
                }

                self.last_error = None;

                Some((response.key, entries))
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                tracing::warn!(%error, "save directory scan failed");

                None
            }
        }
    }

    /// Returns the latest scan failure message for diagnostics.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

/// Copies completed background scans into the menu's cached list.
pub(crate) fn poll(mut catalog: ResMut<SaveCatalog>, mut menu: ResMut<StartMenu>) {
    while let Some((directory, entries)) = catalog.poll() {
        menu.apply_save_entries(directory, entries);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_empty_and_reports_no_scan_error() {
        let mut catalog = SaveCatalog::default();

        assert_eq!(catalog.last_error(), None);
        assert!(
            catalog
                .cached_entries(Path::new("/nonexistent/openfnv-saves"))
                .is_none()
        );
        assert!(catalog.poll().is_none());
    }
}
