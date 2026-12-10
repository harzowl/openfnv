//! Language inventory and codepage selection.

use std::path::Path;

use anyhow::{Result, anyhow};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::Plugin;

/// Returns the Windows codepage for a shipped language token.
#[must_use]
pub fn codepage(language: &str) -> &'static str {
    match language {
        "czech" | "polish" => "windows-1250",
        "russian" => "windows-1251",
        _ => "windows-1252",
    }
}

/// Counts the language-facing asset surface.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Inventory {
    /// String-table files.
    pub strings: usize,

    /// Font files.
    pub fonts: usize,

    /// Voice audio files.
    pub voice: usize,

    /// Lip-sync files.
    pub lip: usize,

    /// Plugins whose localized flag is set.
    pub localized_plugins: usize,

    /// `_lang.esp` plugins.
    pub language_plugins: usize,
}

/// Builds the language inventory from the data directory and mounted assets.
pub fn inventory(source: &AssetSource, data_dir: &Path) -> Result<Inventory> {
    let strings =
        crate::bootstrap::count_assets(source, "strings", &["strings", "dlstrings", "ilstrings"])
            .map_err(|error| anyhow!(error))?;
    let fonts = crate::bootstrap::count_assets(source, "textures\\fonts", &["fnt"])
        .map_err(|error| anyhow!(error))?;
    let voice = crate::bootstrap::count_assets(source, "sound\\voice", &["ogg", "wav", "fuz"])
        .map_err(|error| anyhow!(error))?;
    let lip = crate::bootstrap::count_assets(source, "sound\\voice", &["lip"])
        .map_err(|error| anyhow!(error))?;
    let mut localized_plugins = 0;
    let mut language_plugins = 0;

    for entry in std::fs::read_dir(data_dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if !(name.ends_with(".esm") || name.ends_with(".esp")) {
            continue;
        }
        if name.to_ascii_lowercase().ends_with("_lang.esp") {
            language_plugins += 1;
        }
        let bytes = std::fs::read(&path)?;
        let plugin = Plugin::open(name, bytes)?;
        if plugin.header().flags.is_localized() {
            localized_plugins += 1;
        }
    }

    Ok(Inventory {
        strings,
        fonts,
        voice,
        lip,
        localized_plugins,
        language_plugins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_languages_map_to_their_codepages() {
        assert_eq!(codepage("english"), "windows-1252");
        assert_eq!(codepage("czech"), "windows-1250");
        assert_eq!(codepage("polish"), "windows-1250");
        assert_eq!(codepage("russian"), "windows-1251");
    }
}
