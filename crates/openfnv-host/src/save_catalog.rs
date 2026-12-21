//! Background save metadata scanning and cached directory snapshots.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use openfnv_core::{CancelToken, JobOutcome, JobPolicy, JobService};
use openfnv_save::{Header, SaveEntry};

use crate::menu::StartMenu;

/// Bound on queued save-list scan responses for the default policy.
const DEFAULT_RESPONSE_QUEUE: usize = 2;

/// Automatic retries allowed for a failed save directory scan by default.
const DEFAULT_MAX_RETRIES: u32 = 1;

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

/// Defaulted tuning policy for the background save scanner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bon::Builder)]
pub(crate) struct SaveCatalogPolicy {
    /// Maximum queued scan responses retained for the caller.
    #[builder(default = DEFAULT_RESPONSE_QUEUE)]
    response_queue: usize,

    /// Maximum automatic retries after the first failed scan.
    #[builder(default = DEFAULT_MAX_RETRIES)]
    retries: u32,
}

impl Default for SaveCatalogPolicy {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl SaveCatalogPolicy {
    /// Returns the job policy derived from this scanner policy.
    fn job_policy(self) -> JobPolicy {
        JobPolicy::builder()
            .response_capacity(self.response_queue)
            .max_retries(self.retries)
            .build()
    }
}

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
        Self::builder().build()
    }
}

#[bon::bon]
impl SaveCatalog {
    /// Builds the shared scanner and starts its named worker when available.
    #[builder(start_fn = builder, finish_fn = build)]
    pub(crate) fn open(
        #[builder(default = SaveCatalogPolicy::default())] policy: SaveCatalogPolicy,
    ) -> Self {
        let mut catalog = Self {
            jobs: None,
            requested: None,
            cached_path: None,
            cached_entries: Vec::new(),
            last_error: None,
        };
        let jobs = JobService::builder()
            .thread_name("openfnv-save-scan")
            .policy(policy.job_policy())
            .worker(
                |directory: &PathBuf, _cancel: &CancelToken| match SaveEntry::list(directory) {
                    Ok(entries) => JobOutcome::Completed { value: entries },
                    Err(error) => JobOutcome::Failed {
                        error: SaveCatalogError {
                            message: error.to_string(),
                        },
                    },
                },
            )
            .build();

        match jobs {
            Ok(jobs) => catalog.jobs = Some(jobs),
            Err(error) => {
                catalog.last_error = Some(error.to_string());
                tracing::error!(%error, "save scanner worker failed to start");
            }
        }

        catalog
    }

    /// Queues one directory scan unless the same directory is already in flight.
    pub(crate) fn request(&mut self, directory: &Path) {
        let Some(jobs) = self.jobs.as_mut() else {
            return;
        };
        let path = directory.to_path_buf();

        if self.requested.as_ref() == Some(&path) {
            return;
        }

        let request = path.clone();
        let _generation = jobs.submit(path, request);
        self.requested = Some(directory.to_path_buf());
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
    pub(crate) fn poll(&mut self) -> Option<CompletedScan> {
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

                Some(CompletedScan {
                    directory: response.key,
                    entries,
                })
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

/// Directory and entries returned by one completed background save scan.
pub(crate) struct CompletedScan {
    /// Save directory scanned by the worker request.
    pub(crate) directory: PathBuf,

    /// Sorted save entries found in that directory.
    pub(crate) entries: Vec<SaveEntry>,
}

/// Copies completed background scans into the menu's cached list.
pub(crate) fn poll(mut catalog: ResMut<SaveCatalog>, mut menu: ResMut<StartMenu>) {
    while let Some(scan) = catalog.poll() {
        menu.apply_save_entries(scan.directory, scan.entries);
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

    #[test]
    fn policy_defaults_and_overrides_are_owned_by_the_scanner() {
        let default = SaveCatalogPolicy::default();
        let custom = SaveCatalogPolicy::builder()
            .response_queue(1)
            .retries(0)
            .build();

        assert_eq!(default.response_queue, DEFAULT_RESPONSE_QUEUE);
        assert_eq!(default.retries, DEFAULT_MAX_RETRIES);
        assert_eq!(custom.response_queue, 1);
        assert_eq!(custom.retries, 0);

        let custom_catalog = SaveCatalog::builder().policy(custom).build();

        assert!(custom_catalog.last_error().is_none());
    }
}
