//! Evidence-store tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

mod support;

use support::manifest;

use tempfile::TempDir;

use openfnv_parity::{EvidenceError, EvidenceFile, EvidenceStore};

fn files() -> Vec<EvidenceFile> {
    vec![
        EvidenceFile::public("state/0001.json", b"{\"cell\":\"Goodsprings\"}".to_vec()),
        EvidenceFile::public("events.jsonl", b"{\"kind\":\"load\"}\n".to_vec()),
    ]
}

#[test]
fn a_run_writes_relative_hashes_and_manifest() {
    let temp = TempDir::new().expect("temp");
    let store = EvidenceStore::new(temp.path());

    let record = store
        .write_run("run-1", manifest(), &files())
        .expect("write run");

    assert!(record.run_dir.join("manifest.json").is_file());
    assert!(record.run_dir.join("hashes.sha256").is_file());
    assert_eq!(record.manifest.files.len(), 2);
    assert!(
        record
            .manifest
            .files
            .iter()
            .all(|file| !file.path.starts_with('/'))
    );

    let hashes = fs::read_to_string(record.run_dir.join("hashes.sha256")).expect("hashes");
    assert!(hashes.contains("sha256:"));
    assert!(!hashes.contains(temp.path().to_str().expect("temp path")));
}

#[test]
fn the_same_inputs_write_the_same_manifest() {
    let temp = TempDir::new().expect("temp");
    let store = EvidenceStore::new(temp.path());

    let first = store
        .write_run("run-1", manifest(), &files())
        .expect("first run");
    let first_bytes = fs::read(first.run_dir.join("manifest.json")).expect("first manifest");
    let second = store
        .write_run("run-1", manifest(), &files())
        .expect("second run");
    let second_bytes = fs::read(second.run_dir.join("manifest.json")).expect("second manifest");

    assert_eq!(first_bytes, second_bytes);
}

#[test]
fn an_absolute_file_path_is_rejected() {
    let temp = TempDir::new().expect("temp");
    let store = EvidenceStore::new(temp.path());
    let files = vec![EvidenceFile::public("/tmp/leak.json", b"x".to_vec())];

    assert!(matches!(
        store.write_run("run-1", manifest(), &files),
        Err(EvidenceError::Path { .. })
    ));
}

#[test]
fn a_parent_run_id_is_rejected() {
    let temp = TempDir::new().expect("temp");
    let store = EvidenceStore::new(temp.path());

    assert!(matches!(
        store.write_run("..", manifest(), &files()),
        Err(EvidenceError::Segment { field: "run_id" })
    ));
}

#[test]
fn private_files_go_to_the_private_root() {
    let public = TempDir::new().expect("temp");
    let private = TempDir::new().expect("temp");
    let store = EvidenceStore::new(&public.path()).with_private_root(private.path());
    let files = vec![
        EvidenceFile::public("state/0001.json", b"state".to_vec()),
        EvidenceFile::private("audio/0001.wav", b"riff".to_vec()),
    ];

    let record = store
        .write_run("run-1", manifest(), &files)
        .expect("write run");

    assert_eq!(record.manifest.files.len(), 1);
    assert_eq!(record.private_hashes.len(), 1);
    assert!(
        private
            .path()
            .join("fnv/base/l0/candidate/run-1/audio/0001.wav")
            .is_file()
    );
    assert!(record.run_dir.join("private-hashes.sha256").is_file());
}
