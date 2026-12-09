//! Locates the base master and BSA archives for a run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{LoadOrder, Plugin, Signature};
use tracing::info;

/// The base-game master filename.
const BASE_MASTER: &str = "FalloutNV.esm";

/// Archive extension, compared case-insensitively.
const ARCHIVE_EXTENSION: &str = "bsa";

/// Record signatures counted as combat and magic.
const COMBAT_SIGNATURES: &[Signature] = &[
    Signature::WEAP,
    Signature::ARMO,
    Signature::AMMO,
    Signature::PROJ,
    Signature::EXPL,
    Signature::MGEF,
    Signature::SPEL,
    Signature::PERK,
    Signature::CSTY,
];

/// Record signatures counted as items, containers and crafting.
const ITEM_SIGNATURES: &[Signature] = &[
    Signature::WEAP,
    Signature::ARMO,
    Signature::ARMA,
    Signature::AMMO,
    Signature::CONT,
    Signature::LVLI,
    Signature::LVLN,
    Signature::LVLC,
    Signature::RCPE,
    Signature::RCCT,
    Signature::IMOD,
    Signature::FLST,
    Signature::INGR,
    Signature::ALCH,
    Signature::BOOK,
    Signature::MISC,
    Signature::KEYM,
    Signature::NOTE,
];

/// Record signatures counted as quests and dialogue.
const QUEST_SIGNATURES: &[Signature] = &[
    Signature::QUST,
    Signature::DIAL,
    Signature::INFO,
    Signature::CHAL,
    Signature::SCEN,
];

/// Record signatures counted as audio.
const AUDIO_SIGNATURES: &[Signature] = &[
    Signature::SOUN,
    Signature::MUSC,
    Signature::MSET,
    Signature::IPCT,
    Signature::IPDS,
    Signature::ASPC,
    Signature::TACT,
    Signature::VTYP,
    Signature::REGN,
    Signature::WTHR,
];

/// The plugin order and asset source shared by the running app.
pub struct GameData {
    /// The validated base-master load order.
    pub load_order: Arc<LoadOrder>,

    /// Loose files plus the data directory's archives.
    pub source: Arc<AssetSource>,
}

/// Coverage counts for the gameplay contract areas.
///
/// Areas overlap where a record belongs to more than one domain (a weapon is
/// both a combat record and an item), so the counts are per area, not a
/// partition of all records.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContentCoverage {
    /// Weapon, ammunition, projectile, explosion, magic, perk and combat-style records.
    pub combat: usize,

    /// Armor, container, leveled-list, recipe, mod and item records.
    pub items: usize,

    /// Quest, dialogue, challenge and scene records.
    pub quests: usize,

    /// Script records.
    pub scripts: usize,

    /// Sound, music, media, impact, acoustic, voice-type, region and weather records.
    pub audio: usize,

    /// Menu XML assets.
    pub menu_xml: usize,

    /// Voice audio assets.
    pub voice_files: usize,

    /// Lip-sync assets.
    pub lip_files: usize,
}

/// One plugin's summary for the data audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginAudit {
    /// File name without a directory.
    pub name: String,

    /// Indexed record count.
    pub records: usize,

    /// Distinct record signatures in this plugin.
    pub signatures: usize,

    /// Whether the plugin is marked localised.
    pub localized: bool,

    /// Indexed game-setting records.
    pub gmst_records: usize,

    /// Gameplay-area coverage in this plugin.
    pub content: ContentCoverage,
}

/// A deterministic audit of the retail data directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DataAuditReport {
    /// Parsed plugins in file-name order.
    pub plugins: Vec<PluginAudit>,

    /// Archives found in the data directory.
    pub archives: usize,

    /// Distinct record signatures across every parsed plugin.
    pub signatures: usize,

    /// Game-setting records across every parsed plugin.
    pub gmst_records: usize,

    /// Gameplay-area coverage across every parsed plugin and archive.
    pub content: ContentCoverage,

    /// Plugins that could not be read or parsed.
    pub failures: Vec<String>,
}

impl DataAuditReport {
    /// Returns whether every plugin parsed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.failures.is_empty()
    }
}

/// Audits every plugin and archive in the data directory.
///
/// Names are file names only; no directory path is reported.
pub fn audit(data_dir: &Path) -> Result<DataAuditReport> {
    let archives = find_archives(data_dir)?;
    let mut plugin_paths = find_plugins(data_dir)?;
    plugin_paths.sort_by_key(|path| file_name(path).to_ascii_lowercase());
    let archive_count = archives.len();
    let source = AssetSource::new(data_dir, archives, true);
    let mut report = DataAuditReport {
        archives: archive_count,
        ..DataAuditReport::default()
    };
    if source.archive_count() != archive_count {
        report.failures.push(format!(
            "archives: {} of {archive_count} readable",
            source.archive_count()
        ));
    }
    audit_assets(&source, &mut report);
    let mut signatures = BTreeSet::new();
    audit_plugins(plugin_paths, &mut report, &mut signatures);

    report.signatures = signatures.len();

    Ok(report)
}

/// Parses every plugin and adds its coverage to the report.
fn audit_plugins(
    plugin_paths: Vec<PathBuf>,
    report: &mut DataAuditReport,
    signatures: &mut BTreeSet<Signature>,
) {
    for path in plugin_paths {
        let name = file_name(&path);
        let plugin = std::fs::read(&path)
            .context("read plugin")
            .and_then(|bytes| Plugin::open(name.clone(), bytes).context("parse plugin"));

        let plugin = match plugin {
            Ok(plugin) => plugin,
            Err(error) => {
                report.failures.push(format!("{name}: {error:#}"));
                continue;
            }
        };
        let mut plugin_signatures = BTreeSet::new();
        let mut gmst_records = 0;
        let mut content = ContentCoverage::default();

        for info in plugin.records() {
            plugin_signatures.insert(info.signature);
            signatures.insert(info.signature);
            if info.signature == Signature::GMST {
                gmst_records += 1;
            }
            count_signature(info.signature, &mut content);
        }
        report.gmst_records += gmst_records;
        add_coverage(&mut report.content, content);
        report.plugins.push(PluginAudit {
            name,
            records: plugin.records().len(),
            signatures: plugin_signatures.len(),
            localized: plugin.header().flags.is_localized(),
            gmst_records,
            content,
        });
    }
}

/// Counts the asset classes that the Phase 3 contract needs.
fn audit_assets(source: &AssetSource, report: &mut DataAuditReport) {
    match count_assets(source, "menus", &["xml"]) {
        Ok(count) => report.content.menu_xml = count,
        Err(error) => report.failures.push(error),
    }
    match count_assets(source, r"sound\voice", &["ogg", "wav", "fuz"]) {
        Ok(count) => report.content.voice_files = count,
        Err(error) => report.failures.push(error),
    }
    match count_assets(source, r"sound\voice", &["lip"]) {
        Ok(count) => report.content.lip_files = count,
        Err(error) => report.failures.push(error),
    }
}

/// Counts files under one asset root with the given extensions.
fn count_assets(source: &AssetSource, root: &str, extensions: &[&str]) -> Result<usize, String> {
    let dir = AssetPath::parse(root).map_err(|error| format!("asset root {root}: {error}"))?;
    let paths = source
        .list_recursive(&dir)
        .map_err(|error| format!("list {root}: {error}"))?;

    Ok(paths
        .iter()
        .filter(|path| {
            let name = path.as_str();
            extensions
                .iter()
                .any(|extension| name.ends_with(&format!(".{extension}")))
        })
        .count())
}

/// Adds one plugin's coverage to the report totals.
fn add_coverage(total: &mut ContentCoverage, plugin: ContentCoverage) {
    total.combat += plugin.combat;
    total.items += plugin.items;
    total.quests += plugin.quests;
    total.scripts += plugin.scripts;
    total.audio += plugin.audio;
}

/// Classifies one record into the gameplay coverage areas it belongs to.
fn count_signature(signature: Signature, content: &mut ContentCoverage) {
    if COMBAT_SIGNATURES.contains(&signature) {
        content.combat += 1;
    }
    if ITEM_SIGNATURES.contains(&signature) {
        content.items += 1;
    }
    if QUEST_SIGNATURES.contains(&signature) {
        content.quests += 1;
    }
    if signature == Signature::SCPT {
        content.scripts += 1;
    }
    if AUDIO_SIGNATURES.contains(&signature) {
        content.audio += 1;
    }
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
    find_files(data_dir, |path| has_extension(path, ARCHIVE_EXTENSION))
}

/// Finds plugin files in deterministic case-insensitive name order.
fn find_plugins(data_dir: &Path) -> Result<Vec<PathBuf>> {
    find_files(data_dir, |path| {
        has_extension(path, "esm") || has_extension(path, "esp")
    })
}

/// Finds the files matching a predicate in case-insensitive name order.
fn find_files(data_dir: &Path, matches: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>> {
    let entries =
        std::fs::read_dir(data_dir).with_context(|| format!("read {}", data_dir.display()))?;
    let mut files = Vec::new();

    for entry in entries {
        let path = entry?.path();
        if path.is_file() && matches(&path) {
            files.push(path);
        }
    }

    files.sort_by_key(|path| file_name(path).to_ascii_lowercase());

    Ok(files)
}

/// Returns a path's file name without its directory.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!(
                "openfnv-audit-{}-{label}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).expect("create temporary directory");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn audit_reports_an_empty_directory() {
        let directory = TempDir::new("empty");

        let report = audit(&directory.path).expect("audit empty directory");

        assert!(report.is_ok());
        assert!(report.plugins.is_empty());
        assert_eq!(report.archives, 0);
        assert_eq!(report.signatures, 0);
        assert_eq!(report.content, ContentCoverage::default());
    }

    #[test]
    fn signatures_are_counted_in_their_coverage_areas() {
        let mut content = ContentCoverage::default();

        count_signature(Signature::WEAP, &mut content);
        count_signature(Signature::QUST, &mut content);
        count_signature(Signature::SCPT, &mut content);
        count_signature(Signature::SOUN, &mut content);

        assert_eq!(content.combat, 1);
        assert_eq!(content.items, 1);
        assert_eq!(content.quests, 1);
        assert_eq!(content.scripts, 1);
        assert_eq!(content.audio, 1);
    }

    #[test]
    fn find_plugins_is_case_insensitive_and_sorted() {
        let directory = TempDir::new("plugins");
        for name in ["b.ESP", "A.esm", "notes.txt", "archive.bsa"] {
            std::fs::write(directory.path.join(name), b"").expect("write test file");
        }

        let plugins = find_plugins(&directory.path).expect("find plugins");
        let names: Vec<_> = plugins.iter().map(|path| file_name(path)).collect();

        assert_eq!(names, ["A.esm", "b.ESP"]);
    }
}
