//! Evidence storage and deterministic run records.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::model::{FileHash, Manifest, SchemaError, Side};

/// One file to write into a run record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceFile {
    /// Path relative to the run directory.
    pub path: String,

    /// File bytes.
    pub bytes: Vec<u8>,

    /// Store this file only in the private retail store.
    pub private: bool,
}

impl EvidenceFile {
    /// Builds a public evidence file.
    pub fn public(path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self::new(path, bytes, false)
    }

    /// Builds a private evidence file.
    pub fn private(path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self::new(path, bytes, true)
    }

    fn new(path: impl Into<String>, bytes: impl Into<Vec<u8>>, private: bool) -> Self {
        Self {
            path: path.into(),
            bytes: bytes.into(),
            private,
        }
    }
}

/// A written run record.
#[derive(Debug, Clone, PartialEq)]
pub struct RunRecord {
    /// Manifest written for the run.
    pub manifest: Manifest,

    /// Public run directory.
    pub run_dir: PathBuf,

    /// Hashes of private files, relative to the private store.
    pub private_hashes: Vec<FileHash>,
}

/// Evidence store with a public root and an optional private root.
#[derive(Debug, Clone)]
pub struct EvidenceStore {
    root: PathBuf,
    private_root: Option<PathBuf>,
}

impl EvidenceStore {
    /// Builds a store with a public evidence root.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            private_root: None,
        }
    }

    /// Adds a private root for retail-derived files.
    #[must_use]
    pub fn with_private_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.private_root = Some(root.into());
        self
    }

    /// Writes a run under `<root>/<scenario>/<side>/<run_id>`.
    ///
    /// Public files are listed in the manifest with relative paths. Private
    /// files go to the private root and are hashed separately.
    pub fn write_run(
        &self,
        run_id: &str,
        mut manifest: Manifest,
        files: &[EvidenceFile],
    ) -> Result<RunRecord, EvidenceError> {
        manifest.validate()?;
        validate_segment("run_id", run_id)?;
        validate_relative("scenario", &manifest.scenario)?;

        let side = match manifest.side {
            Side::Oracle => "oracle",
            Side::Candidate => "candidate",
        };
        let run_dir = self.root.join(&manifest.scenario).join(side).join(run_id);
        let private_dir = self
            .private_root
            .as_ref()
            .map(|root| root.join(&manifest.scenario).join(side).join(run_id));

        let mut public = Vec::new();
        let mut private = Vec::new();
        for file in files {
            validate_relative("files.path", &file.path)?;
            if file.private {
                let Some(private_dir) = &private_dir else {
                    return Err(EvidenceError::PrivateUnavailable);
                };
                let path = private_dir.join(&file.path);
                write_file(&path, &file.bytes)?;
                private.push(FileHash {
                    path: file.path.clone(),
                    sha256: hash_bytes(&file.bytes),
                });
            } else {
                let path = run_dir.join(&file.path);
                write_file(&path, &file.bytes)?;
                public.push(FileHash {
                    path: file.path.clone(),
                    sha256: hash_bytes(&file.bytes),
                });
            }
        }
        public.sort_by(|left, right| left.path.cmp(&right.path));
        private.sort_by(|left, right| left.path.cmp(&right.path));
        manifest.files = public;

        let manifest_bytes =
            serde_json::to_vec_pretty(&manifest).map_err(|error| EvidenceError::Json {
                message: error.to_string(),
            })?;
        let manifest_path = run_dir.join("manifest.json");
        write_file(&manifest_path, &manifest_bytes)?;

        let mut hashes = manifest
            .files
            .iter()
            .map(|file| format!("{}  {}", file.sha256, file.path))
            .collect::<Vec<_>>();
        hashes.push(format!("{}  manifest.json", hash_bytes(&manifest_bytes)));
        write_file(&run_dir.join("hashes.sha256"), hashes.join("\n").as_bytes())?;

        if !private.is_empty() {
            let mut lines = private
                .iter()
                .map(|file| format!("{}  {}", file.sha256, file.path))
                .collect::<Vec<_>>();
            lines.sort();
            write_file(
                &run_dir.join("private-hashes.sha256"),
                lines.join("\n").as_bytes(),
            )?;
        }

        Ok(RunRecord {
            manifest,
            run_dir,
            private_hashes: private,
        })
    }
}

/// Evidence write or validation failure.
#[derive(Debug, Error)]
pub enum EvidenceError {
    /// A schema was invalid.
    #[error(transparent)]
    Schema {
        /// Underlying schema error.
        #[from]
        source: SchemaError,
    },

    /// A file could not be written.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// Failing path.
        path: PathBuf,

        /// Operating-system error.
        #[source]
        source: io::Error,
    },

    /// A run or scenario segment is not a safe path component.
    #[error("invalid path segment in {field}")]
    Segment {
        /// Field name.
        field: &'static str,
    },

    /// A file path is not relative and safe.
    #[error("invalid relative path in {field}: {path}")]
    Path {
        /// Field name.
        field: &'static str,

        /// Rejected path.
        path: String,
    },

    /// A private file was requested without a private root.
    #[error("private evidence root is not configured")]
    PrivateUnavailable,

    /// JSON serialisation failed.
    #[error("JSON error: {message}")]
    Json {
        /// Parser message.
        message: String,
    },
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), EvidenceError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| EvidenceError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, bytes).map_err(|source| EvidenceError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn hash_bytes(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn validate_segment(field: &'static str, value: &str) -> Result<(), EvidenceError> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
        || value.contains(':')
    {
        return Err(EvidenceError::Segment { field });
    }

    Ok(())
}

fn validate_relative(field: &'static str, path: &str) -> Result<(), EvidenceError> {
    if !crate::model::is_relative_path(path) {
        return Err(EvidenceError::Path {
            field,
            path: path.to_string(),
        });
    }

    Ok(())
}
