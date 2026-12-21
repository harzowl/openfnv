//! Synthetic BSA tests.
//!
//! The builder writes the same layout as the reader: folder name, file records,
//! file-name table and data. No game files are involved.

mod hardening;
pub(crate) mod synthetic;

use std::path::PathBuf;

use openfnv_test_support::write_temp;
use tempfile::TempDir;

use self::synthetic::Builder;
use crate::archive::path::ArchivePath;
use crate::{Archive, BsaError, Entry};

fn apath(value: &str) -> ArchivePath {
    ArchivePath::parse(value).expect("path")
}

fn archive(builder: &Builder) -> (TempDir, PathBuf) {
    let temp = write_temp("test.bsa", &builder.write());

    (temp.directory, temp.path)
}

fn open(builder: &Builder) -> (TempDir, Archive) {
    let (dir, path) = archive(builder);
    let archive = Archive::open(&path).expect("open");

    (dir, archive)
}

fn entry<'a>(archive: &'a Archive, value: &str) -> &'a Entry {
    archive.find(&apath(value)).expect("find")
}

fn read(archive: &Archive, value: &str) -> Vec<u8> {
    archive.read(&apath(value)).expect("read")
}

fn assert_open_fails(builder: &Builder) {
    let (_dir, path) = archive(builder);
    assert!(Archive::open(&path).is_err());
}

fn check_without_names(builder: Builder, file: Option<&str>, folder: Option<&str>, data: &[u8]) {
    let (_dir, archive) = open(&builder);
    let found = entry(&archive, "textures\\foo.dds");

    assert_eq!(found.file_name(), file);
    assert_eq!(found.folder_name(), folder);
    assert!(archive.list_all().is_empty());
    assert_eq!(read(&archive, "textures\\foo.dds"), data);
}

#[test]
fn reads_uncompressed_files_and_lists_names() {
    let builder = Builder::new()
        .file("textures", "foo.dds", b"hello")
        .file("textures", "bar.dds", b"world");
    let (_dir, archive) = open(&builder);
    let foo = entry(&archive, "textures\\foo.dds");
    let all = archive.list_all();

    assert_eq!(archive.version(), 0x68);
    assert_eq!(foo.folder_name(), Some("textures"));
    assert_eq!(foo.file_name(), Some("foo.dds"));
    assert!(!foo.compressed());
    assert_eq!(all.len(), 2);
    assert!(all.contains(&apath("textures\\bar.dds")));
    assert_eq!(read(&archive, "textures\\foo.dds"), b"hello");
}

#[test]
fn reads_compressed_files() {
    let payload = b"a compressed payload";
    let builder = Builder::new().compressed_file("textures", "foo.dds", payload);
    let (_dir, archive) = open(&builder);
    let found = entry(&archive, "textures\\foo.dds");

    assert!(found.compressed());
    assert_eq!(
        archive.uncompressed_size(found).expect("size"),
        payload.len() as u64
    );
    assert_eq!(read(&archive, "textures\\foo.dds"), payload);
}

#[test]
fn reads_embedded_name_blocks() {
    let builder = Builder::new()
        .file("textures", "foo.dds", b"embedded")
        .embedded_names();
    let (_dir, archive) = open(&builder);

    assert_eq!(read(&archive, "textures\\foo.dds"), b"embedded");
}

#[test]
fn works_without_name_tables() {
    let mut builder = Builder::new();
    builder.file_names = false;
    check_without_names(
        builder.file("textures", "foo.dds", b"nameless"),
        None,
        Some("textures"),
        b"nameless",
    );

    let mut builder = Builder::new();
    builder.folder_names = false;
    check_without_names(
        builder.file("textures", "foo.dds", b"folderless"),
        Some("foo.dds"),
        None,
        b"folderless",
    );
}

#[test]
fn missing_file_is_reported() {
    let builder = Builder::new().file("textures", "foo.dds", b"hello");
    let (_dir, archive) = open(&builder);

    assert!(matches!(
        archive.read(&apath("textures\\missing.dds")),
        Err(BsaError::NotFound { .. })
    ));
}

#[test]
fn rejects_bad_signature() {
    let builder = Builder::new().file("textures", "foo.dds", b"hello");
    let mut bytes = builder.write();
    bytes[0] = b'X';

    let temp = write_temp("bad.bsa", &bytes);

    assert!(Archive::open(&temp.path).is_err());
}

#[test]
fn rejects_xbox_archives() {
    let mut builder = Builder::new();
    builder.xbox = true;

    let builder = builder.file("textures", "foo.dds", b"hello");

    assert_open_fails(&builder);
}

#[test]
fn rejects_unsupported_version() {
    let mut builder = Builder::new();
    builder.version = 0x69;

    let builder = builder.file("textures", "foo.dds", b"hello");

    assert_open_fails(&builder);
}

#[test]
fn rejects_truncated_file_data() {
    let builder = Builder::new().file("textures", "foo.dds", b"hello");
    let mut bytes = builder.write();
    bytes.truncate(bytes.len() - 1);

    let temp = write_temp("truncated.bsa", &bytes);
    let archive = Archive::open(&temp.path).expect("open");

    assert!(archive.read(&apath("textures\\foo.dds")).is_err());
}
