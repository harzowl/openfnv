use std::collections::BTreeSet;
use std::path::Path;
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

#[test]
fn opens_the_full_official_load_order_from_retail_data() {
    let Ok(data_dir) = std::env::var("OPENFNV_GAME_DATA_DIR") else {
        return;
    };

    let data = open(Path::new(&data_dir), true).expect("open retail data");

    assert_eq!(data.load_order.plugins().len(), 10);
    assert_eq!(data.load_order.plugins()[0].name(), BASE_MASTER);
}

#[test]
fn official_plugins_follow_the_recorded_order_and_skip_missing_packs() {
    let present: BTreeSet<String> = OFFICIAL_PLUGINS
        .iter()
        .filter(|name| **name != "CaravanPack.esm")
        .map(|name| name.to_ascii_lowercase())
        .collect();

    let ordered = official_plugins(&present);

    assert_eq!(ordered.len(), OFFICIAL_PLUGINS.len() - 1);
    assert_eq!(ordered[0], BASE_MASTER);
    assert!(!ordered.contains(&"CaravanPack.esm"));
    assert_eq!(ordered[1], "GunRunnersArsenal.esm");
}

#[test]
fn archive_priority_orders_the_mount_set() {
    let update = archive_priority(Path::new("Update.bsa"));
    let addon = archive_priority(Path::new("DeadMoney - Main.bsa"));
    let base = archive_priority(Path::new("Fallout - Meshes.bsa"));
    let marker = archive_priority(Path::new("Fallout - Invalidation.bsa"));

    assert!(update < addon);
    assert!(addon < base);
    assert!(base < marker);
    assert!(is_invalidation_marker(Path::new(
        "Fallout - Invalidation.bsa"
    )));
    assert!(!is_invalidation_marker(Path::new("Update.bsa")));
}
