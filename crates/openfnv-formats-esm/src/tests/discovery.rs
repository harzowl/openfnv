//! Installed plugin discovery and load-order tests.

use std::fs::File;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::installed_plugin_paths;
use crate::tests::flags;

use super::synthetic::{HeaderSpec, header};

fn empty_header(raw_flags: u32, masters: &[&str]) -> Vec<u8> {
    header(HeaderSpec {
        flags: flags(raw_flags),
        version: 1.34,
        record_count: 0,
        next_object_id: 0x800,
        form_version: 2,
        masters: masters
            .iter()
            .map(|name| ((*name).to_string(), 0))
            .collect(),
        author: None,
        description: None,
    })
}

fn write_with_time(directory: &std::path::Path, name: &str, bytes: &[u8], seconds: u64) {
    let path = directory.join(name);
    std::fs::write(&path, bytes).expect("write plugin");

    let file = File::options()
        .write(true)
        .open(&path)
        .expect("open plugin for timestamp");
    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
        .expect("set timestamp");
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

fn temp_root() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("temp dir");
    let root = directory.path().to_path_buf();

    (directory, root)
}

fn plugin(root: &std::path::Path, name: &str, master: bool, masters: &[&str], seconds: u64) {
    let flags = if master { 0x1 } else { 0 };
    write_with_time(root, name, &empty_header(flags, masters), seconds);
}

fn marker(root: &std::path::Path, name: &str) {
    write_with_time(root, name, b"display", 10);
}

fn discovered(root: &std::path::Path) -> Vec<String> {
    names(&installed_plugin_paths(root).expect("discover"))
}

#[test]
fn discovers_base_and_marker_enabled_plugins_in_retail_order() {
    let (_directory, root) = temp_root();
    plugin(&root, "HonestHearts.esm", true, &["FalloutNV.esm"], 3);
    plugin(&root, "DeadMoney.esm", true, &["FalloutNV.esm"], 2);
    plugin(&root, "FalloutNV.esm", true, &[], 1);
    plugin(&root, "Mod.esp", false, &["FalloutNV.esm"], 4);
    marker(&root, "DeadMoney.NAM");
    marker(&root, "HONESTHEARTS.nam");
    write_with_time(&root, "Broken.esm", b"", 0);

    assert_eq!(
        discovered(&root),
        ["FalloutNV.esm", "DeadMoney.esm", "HonestHearts.esm"]
    );
}

#[test]
fn moves_declared_masters_before_dependents() {
    let (_directory, root) = temp_root();
    plugin(&root, "FalloutNV.esm", true, &[], 1);
    plugin(&root, "Dependent.esm", true, &["Parent.esm"], 2);
    plugin(&root, "Parent.esm", true, &["FalloutNV.esm"], 3);
    marker(&root, "Dependent.nam");
    marker(&root, "Parent.nam");

    assert_eq!(
        discovered(&root),
        ["FalloutNV.esm", "Parent.esm", "Dependent.esm"]
    );
}

#[test]
fn non_master_plugins_sort_after_masters() {
    let (_directory, root) = temp_root();
    plugin(&root, "FalloutNV.esm", true, &[], 5);
    plugin(&root, "Earlier.esp", false, &["FalloutNV.esm"], 1);
    marker(&root, "Earlier.nam");

    assert_eq!(discovered(&root), ["FalloutNV.esm", "Earlier.esp"]);
}

#[test]
fn missing_base_plugin_reports_the_base_filename() {
    let directory = tempfile::tempdir().expect("temp dir");

    let error = installed_plugin_paths(directory.path()).expect_err("missing base");

    assert!(
        matches!(error, crate::EsmError::Io { path, .. } if path.file_name().is_some_and(|name| name == "FalloutNV.esm"))
    );
}
