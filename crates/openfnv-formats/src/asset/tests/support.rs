use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// A temporary directory removed when the guard drops.
pub(crate) struct TempDir {
    /// Directory owned by this guard.
    path: PathBuf,
}

impl TempDir {
    /// Creates a uniquely named directory under the system temporary root.
    pub(crate) fn new(label: &str) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);

        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = env::temp_dir().join(format!(
            "openfnv-formats-{}-{label}-{id}-{nanos}",
            process::id()
        ));

        fs::create_dir_all(&path).expect("create temporary directory");
        Self { path }
    }

    /// Returns the directory path.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
