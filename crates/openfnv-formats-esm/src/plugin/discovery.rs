//! Installed official plugin discovery and retail file-list ordering.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{EsmError, Result};
use crate::record::header::PluginHeader;

/// Base plugin filename, opened even without a `.NAM` marker.
const BASE_PLUGIN_NAME: &str = "FalloutNV.esm";

/// Suffix of the retail auto-enable marker beside official add-on plugins.
const NAM_SUFFIX: &str = ".nam";

/// Candidate plugin found in the data directory.
struct Candidate {
    /// Filename as stored in the directory.
    name: String,

    /// Full path used to open the plugin.
    path: PathBuf,

    /// Whether the `TES4` master flag is set.
    is_master: bool,

    /// Declared master filenames.
    masters: Vec<String>,

    /// Last-write timestamp used by the retail file-list sort.
    modified: SystemTime,
}

/// One `.esm` or `.esp` file discovered in a plugin data directory.
struct ScannedPlugin {
    /// Lower-case filename used for marker matching and ordering.
    lower_name: String,

    /// Filename as stored on disk, passed through to the plugin entry.
    name: String,

    /// Full path opened to read the `TES4` header.
    path: PathBuf,
}

/// Plugin and marker entries read from one data directory.
struct DirectoryScan {
    /// Candidate plugin files sorted by lower-case filename.
    files: Vec<ScannedPlugin>,

    /// Lower-case `.NAM` marker filenames.
    markers: HashSet<String>,
}

/// Returns the installed base plugin, official add-ons and auto-enabled
/// plugins in retail file-list order.
///
/// The directory scan follows the engine's file list: every `.esm` and `.esp`
/// is considered, the base plugin is always enabled, and another plugin is
/// enabled when a sibling `.NAM` marker exists. Master files sort before
/// plugins, equal groups sort by ascending last-write time, and declared
/// masters move before their dependents. The resulting slice fixes load-order
/// positions and therefore every resolved FormID index.
pub fn installed_plugin_paths(directory: &Path) -> Result<Vec<PathBuf>> {
    let scan = scan_directory(directory)?;
    let mut candidates = Vec::new();
    let mut found_base = false;

    for file in scan.files {
        if file.lower_name == BASE_PLUGIN_NAME.to_ascii_lowercase() {
            found_base = true;
        } else if !enabled_by_marker(&file.lower_name, &scan.markers) {
            continue;
        }

        candidates.push(open_candidate(file.name, file.path)?);
    }

    if !found_base {
        return Err(missing_base(directory));
    }

    order_candidates(&mut candidates);

    Ok(candidates
        .into_iter()
        .map(|candidate| candidate.path)
        .collect())
}

/// Reads plugin and `.NAM` entries from one data directory.
fn scan_directory(directory: &Path) -> Result<DirectoryScan> {
    let entries = std::fs::read_dir(directory).map_err(|source| EsmError::Directory { source })?;
    let mut files = Vec::new();
    let mut markers = HashSet::new();

    for entry in entries {
        let entry = entry.map_err(|source| EsmError::Directory { source })?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();

        if lower.ends_with(NAM_SUFFIX) {
            markers.insert(lower.clone());
        }

        if path.is_file()
            && (lower.ends_with(".esm") || lower.ends_with(".esp"))
            && path.metadata().is_ok_and(|metadata| metadata.len() > 0)
        {
            files.push(ScannedPlugin {
                lower_name: lower,
                name: name.to_string(),
                path,
            });
        }
    }

    files.sort_by(|left, right| left.lower_name.cmp(&right.lower_name));

    Ok(DirectoryScan { files, markers })
}

/// Opens the header and timestamp metadata for one discovered plugin.
fn open_candidate(name: String, path: PathBuf) -> Result<Candidate> {
    let header = PluginHeader::open(&path)?;
    let modified = path
        .metadata()
        .and_then(|metadata| metadata.modified())
        .unwrap_or(UNIX_EPOCH);

    Ok(Candidate {
        name,
        path,
        is_master: header.is_master(),
        masters: header.master_names().map(str::to_string).collect(),
        modified,
    })
}

/// Builds the missing base-plugin I/O error.
fn missing_base(directory: &Path) -> EsmError {
    EsmError::Io {
        path: directory.join(BASE_PLUGIN_NAME),
        source: io::Error::from(io::ErrorKind::NotFound),
    }
}

/// Returns whether a non-base plugin has an installed `.NAM` marker.
fn enabled_by_marker(lower_name: &str, marker_names: &HashSet<String>) -> bool {
    let stem = lower_name
        .rsplit_once('.')
        .map_or(lower_name, |(stem, _)| stem);
    let mut marker = String::with_capacity(stem.len() + NAM_SUFFIX.len());
    marker.push_str(stem);
    marker.push_str(NAM_SUFFIX);

    marker_names.contains(&marker)
}

/// Applies the retail load-order rule to discovered plugin candidates.
fn order_candidates(candidates: &mut Vec<Candidate>) {
    candidates.sort_by(|left, right| {
        right
            .is_master
            .cmp(&left.is_master)
            .then_with(|| left.modified.cmp(&right.modified))
            .then_with(|| {
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase())
            })
    });

    let mut index = 0;

    while index < candidates.len() {
        let masters = candidates[index].masters.clone();
        let mut moved = false;

        for master in masters {
            let Some(position) = candidates
                .iter()
                .position(|candidate| candidate.name.eq_ignore_ascii_case(&master))
            else {
                continue;
            };

            if position > index {
                let candidate = candidates.remove(position);
                candidates.insert(index, candidate);
                moved = true;
                break;
            }
        }

        if !moved {
            index += 1;
        }
    }
}
