//! Locates the base master and BSA archives for a run.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{LoadOrder, Plugin};
use tracing::info;

/// The base-game master filename.
const BASE_MASTER: &str = "FalloutNV.esm";

/// Archive extension, compared case-insensitively.
const ARCHIVE_EXTENSION: &str = "bsa";

/// The plugin order and asset source shared by the running app.
pub struct GameData {
    /// The validated base-master load order.
    pub load_order: Arc<LoadOrder>,

    /// Loose files plus the data directory's archives.
    pub source: Arc<AssetSource>,
}

/// Opens the base master and builds the archive-backed asset source.
pub fn open(data_dir: &Path) -> Result<GameData> {
    let plugin_path = find_base_master(data_dir)?;
    let plugin_name = plugin_path
        .file_name()
        .and_then(|name| name.to_str())
        .context("base master has a non-Unicode filename")?
        .to_string();
    let bytes =
        std::fs::read(&plugin_path).with_context(|| format!("read {}", plugin_path.display()))?;
    let plugin = Plugin::open(plugin_name, bytes).context("parse the base master")?;
    let load_order = LoadOrder::new(vec![plugin]).context("validate the base master")?;
    let archives = find_archives(data_dir)?;
    let archive_count = archives.len();
    let source = AssetSource::new(data_dir, archives, true);

    info!(
        plugins = load_order.plugins().len(),
        archives = archive_count,
        "game data opened"
    );

    Ok(GameData {
        load_order: Arc::new(load_order),
        source: Arc::new(source),
    })
}

/// Finds `FalloutNV.esm` with a case-insensitive name comparison.
fn find_base_master(data_dir: &Path) -> Result<PathBuf> {
    let entries =
        std::fs::read_dir(data_dir).with_context(|| format!("read {}", data_dir.display()))?;

    for entry in entries {
        let path = entry?.path();
        if is_file_named(&path, BASE_MASTER) {
            return Ok(path);
        }
    }

    bail!("{BASE_MASTER} is not in the data directory")
}

/// Finds BSA archives in a deterministic case-insensitive name order.
fn find_archives(data_dir: &Path) -> Result<Vec<PathBuf>> {
    let entries =
        std::fs::read_dir(data_dir).with_context(|| format!("read {}", data_dir.display()))?;
    let mut archives = Vec::new();

    for entry in entries {
        let path = entry?.path();
        if path.is_file() && has_extension(&path, ARCHIVE_EXTENSION) {
            archives.push(path);
        }
    }

    archives.sort_by_key(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    });

    Ok(archives)
}

/// Returns whether a path is a file with the requested name, ignoring case.
fn is_file_named(path: &Path, name: &str) -> bool {
    path.is_file()
        && path
            .file_name()
            .and_then(|file| file.to_str())
            .is_some_and(|file| file.eq_ignore_ascii_case(name))
}

/// Returns whether a path has an extension, ignoring case.
fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
}
