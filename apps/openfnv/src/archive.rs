//! Archive mount ordering.

use std::path::Path;

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use crate::bootstrap::{file_name, find_archives, find_plugins};

/// Patch archive that overrides base assets.
const UPDATE_ARCHIVE: &str = "update.bsa";

/// Archive-invalidation marker; it is not mounted as content.
const INVALIDATION_ARCHIVE: &str = "fallout - invalidation.bsa";

/// Base archive order from the shipped archive list.
const BASE_ARCHIVES: &[&str] = &[
    "fallout - textures.bsa",
    "fallout - textures2.bsa",
    "fallout - meshes.bsa",
    "fallout - voices1.bsa",
    "fallout - sound.bsa",
    "fallout - misc.bsa",
];

/// Add-on archive prefixes in the recorded load order.
const ADDON_ARCHIVES: &[&str] = &[
    "gunrunnersarsenal",
    "lonesomeroad",
    "oldworldblues",
    "honesthearts",
    "deadmoney",
    "mercenarypack",
    "tribalpack",
    "caravanpack",
    "classicpack",
];

/// Returns the archive priority and tie-break order.
pub(crate) fn archive_priority(path: &Path) -> (u8, usize, String) {
    let name = file_name(path).to_ascii_lowercase();

    if name == UPDATE_ARCHIVE {
        return (0, 0, name);
    }

    if let Some(index) = ADDON_ARCHIVES
        .iter()
        .position(|prefix| name.starts_with(prefix))
    {
        return (1, index, name);
    }

    if let Some(index) = BASE_ARCHIVES.iter().position(|base| name == *base) {
        return (2, index, name);
    }

    if name == INVALIDATION_ARCHIVE {
        return (4, 0, name);
    }

    (3, 0, name)
}

/// Returns whether a path is the archive-invalidation marker.
pub(crate) fn is_invalidation_marker(path: &Path) -> bool {
    file_name(path).eq_ignore_ascii_case(INVALIDATION_ARCHIVE)
}

/// Returns the mounted archive file names in priority order.
pub fn archive_order(data_dir: &Path) -> Result<Vec<String>> {
    Ok(find_archives(data_dir)?
        .into_iter()
        .filter(|path| !is_invalidation_marker(path))
        .map(|path| file_name(&path))
        .collect())
}

/// Returns a content hash of the plugin set without exposing a path.
pub fn plugin_set_hash(data_dir: &Path) -> Result<String> {
    let mut paths = find_plugins(data_dir)?;
    paths.sort_by_key(|path| file_name(path).to_ascii_lowercase());

    let mut hasher = Sha256::new();

    for path in paths {
        let name = file_name(&path);
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());

        let mut file = std::fs::File::open(&path).with_context(|| format!("hash {name}"))?;
        let mut buffer = [0u8; 64 * 1024];

        loop {
            let read = std::io::Read::read(&mut file, &mut buffer)
                .with_context(|| format!("hash {name}"))?;

            if read == 0 {
                break;
            }

            hasher.update(&buffer[..read]);
        }
    }

    Ok(format!("sha256:{:x}", hasher.finalize()))
}
