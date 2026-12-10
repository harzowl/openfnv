use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::asset::{AssetKind, AssetPath, AssetSource, PathError};

use super::support::TempDir;
use super::synthetic::{ArchiveSpec, write};

fn parse(path: &str) -> AssetPath {
    AssetPath::parse(path).expect("parse asset path")
}

fn archive_path(temp: &TempDir, name: &str) -> PathBuf {
    temp.path().join(name)
}

fn write_loose(temp: &TempDir, relative: &str, data: &[u8]) {
    let path = temp.path().join(relative);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create loose directory");
    }

    fs::write(path, data).expect("write loose file");
}

fn open_bytes(source: &AssetSource, path: &AssetPath) -> Vec<u8> {
    source
        .open(path)
        .expect("open asset")
        .expect("asset is present")
        .as_ref()
        .to_vec()
}

fn single_source(
    temp: &TempDir,
    archive_name: &str,
    spec: &ArchiveSpec,
    loose_override: bool,
) -> AssetSource {
    let archive = archive_path(temp, archive_name);
    write(&archive, spec);

    AssetSource::new(temp.path(), vec![archive], loose_override)
}

#[test]
fn model_paths_add_the_meshes_directory_once() {
    let expected = parse("meshes\\landscape\\nv_rocks\\nvn_rockcanyon14.nif");

    assert_eq!(
        AssetPath::model("landscape\\nv_rocks\\nvn_rockcanyon14.nif").expect("model path"),
        expected
    );
    assert_eq!(
        AssetPath::model("Landscape/NV_Rocks/NVN_RockCanyon14.NIF").expect("model path"),
        expected
    );
    assert_eq!(
        AssetPath::model("meshes\\landscape\\nv_rocks\\nvn_rockcanyon14.nif")
            .expect("prefixed model path"),
        expected
    );
}

#[test]
fn texture_paths_add_the_textures_directory_once() {
    let expected = parse("textures\\landscape\\nv_rocks\\rock01.dds");

    assert_eq!(
        AssetPath::texture("landscape\\nv_rocks\\rock01.dds").expect("texture path"),
        expected
    );
    assert_eq!(
        AssetPath::texture("Textures/Landscape/NV_Rocks/Rock01.DDS").expect("texture path"),
        expected
    );
    assert_eq!(
        AssetPath::texture("textures\\landscape\\nv_rocks\\rock01.dds")
            .expect("prefixed texture path"),
        expected
    );
}

#[test]
fn normalises_case_separators_and_data_prefix() {
    let canonical = parse("textures\\effects\\foo.dds");

    assert_eq!(canonical.as_str(), "textures\\effects\\foo.dds");
    assert_eq!(parse("Textures/Effects/Foo.DDS"), canonical);
    assert_eq!(parse("data\\TEXTURES\\Effects\\Foo.dds"), canonical);
    assert_eq!(parse("DATA/textures/effects/foo.dds"), canonical);
    assert_eq!(
        canonical.to_path_buf(),
        PathBuf::from("textures").join("effects").join("foo.dds")
    );
}

#[test]
fn strips_only_one_data_prefix() {
    assert_eq!(parse("data\\data\\x.dds").as_str(), "data\\x.dds");
}

#[test]
fn rejects_absolute_parent_and_empty_paths() {
    assert!(matches!(AssetPath::parse(""), Err(PathError::Empty)));
    assert!(matches!(
        AssetPath::parse("/textures/foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        AssetPath::parse("\\textures\\foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        AssetPath::parse("C:\\textures\\foo.dds"),
        Err(PathError::Absolute)
    ));
    assert!(matches!(
        AssetPath::parse("textures\\..\\foo.dds"),
        Err(PathError::ParentDirectory)
    ));
    assert!(matches!(
        AssetPath::parse("textures\\.\\foo.dds"),
        Err(PathError::CurrentDirectory)
    ));
}

#[test]
fn first_archive_in_order_wins() {
    let temp = TempDir::new("priority");
    let first = archive_path(&temp, "first.bsa");
    let second = archive_path(&temp, "second.bsa");
    let path = parse("textures\\shared.dds");

    write(
        &first,
        &ArchiveSpec::new().file("textures", "shared.dds", b"first"),
    );
    write(
        &second,
        &ArchiveSpec::new().file("textures", "shared.dds", b"second"),
    );

    let source = AssetSource::new(temp.path(), vec![first.clone(), second.clone()], false);
    assert_eq!(open_bytes(&source, &path), b"first");

    let reversed = AssetSource::new(temp.path(), vec![second, first], false);
    assert_eq!(open_bytes(&reversed, &path), b"second");
}

#[test]
fn reads_a_compressed_file() {
    let temp = TempDir::new("compressed");
    let archive = archive_path(&temp, "textures.bsa");
    let path = parse("textures\\compressed.dds");
    let expected = b"a longer payload that still fits the synthetic writer";

    write(
        &archive,
        &ArchiveSpec::new().compressed_file("textures", "compressed.dds", expected),
    );

    let source = AssetSource::new(temp.path(), vec![archive], false);
    assert_eq!(open_bytes(&source, &path), expected);

    let location = source.locate(&path).expect("located compressed file");
    assert_eq!(location.kind, AssetKind::Archived);
    assert!(location.compressed);
    assert_eq!(location.size, expected.len() as u64);
}

#[test]
fn missing_name_tables_still_look_up_by_hash() {
    let temp = TempDir::new("no-names");
    let path = parse("textures\\hidden.dds");
    let mut spec = ArchiveSpec::new().file("textures", "hidden.dds", b"hash only");
    spec.folder_names = false;
    spec.file_names = false;

    let source = single_source(&temp, "nameless.bsa", &spec, false);

    assert_eq!(open_bytes(&source, &path), b"hash only");
    assert!(source.list(&parse("textures")).expect("list").is_empty());
}

#[test]
fn loose_file_overrides_when_enabled() {
    let temp = TempDir::new("loose");
    let archive = archive_path(&temp, "textures.bsa");
    let path = parse("textures\\shared.dds");

    write_loose(&temp, "textures/shared.dds", b"loose");
    write(
        &archive,
        &ArchiveSpec::new().file("textures", "shared.dds", b"archived"),
    );

    let loose_wins = AssetSource::new(temp.path(), vec![archive.clone()], true);
    assert_eq!(open_bytes(&loose_wins, &path), b"loose");
    assert_eq!(
        loose_wins.locate(&path).expect("located").kind,
        AssetKind::Loose
    );

    let archive_wins = AssetSource::new(temp.path(), vec![archive], false);
    assert_eq!(open_bytes(&archive_wins, &path), b"archived");
    assert_eq!(
        archive_wins.locate(&path).expect("located").kind,
        AssetKind::Archived
    );
}

#[test]
fn loose_file_is_a_fallback_when_archives_miss() {
    let temp = TempDir::new("loose-fallback");
    let archive = archive_path(&temp, "empty.bsa");
    let path = parse("textures\\only-loose.dds");

    write_loose(&temp, "textures/only-loose.dds", b"loose fallback");
    write(&archive, &ArchiveSpec::new());

    let source = AssetSource::new(temp.path(), vec![archive], false);
    assert_eq!(open_bytes(&source, &path), b"loose fallback");
}

#[test]
fn bad_hash_is_not_found() {
    let temp = TempDir::new("bad-hash");
    let archive = archive_path(&temp, "bad.bsa");
    let path = parse("textures\\wrong.dds");

    write(
        &archive,
        &ArchiveSpec::new().corrupt_file("textures", "wrong.dds", b"unreachable"),
    );

    let source = AssetSource::new(temp.path(), vec![archive], false);
    assert!(source.open(&path).expect("open").is_none());
    assert!(!source.exists(&path));
}

#[test]
fn cache_returns_the_same_allocation() {
    let temp = TempDir::new("cache");
    let archive = archive_path(&temp, "cache.bsa");
    let path = parse("textures\\cached.dds");

    write(
        &archive,
        &ArchiveSpec::new().file("textures", "cached.dds", b"cached bytes"),
    );

    let source = AssetSource::new(temp.path(), vec![archive], false);
    let first = source.open(&path).expect("open").expect("first read");
    let second = source.open(&path).expect("open").expect("second read");

    assert!(Arc::ptr_eq(&first, &second));
}

#[test]
fn bad_archive_is_logged_and_skipped() {
    let temp = TempDir::new("bad-archive");
    let bad = archive_path(&temp, "broken.bsa");
    let good = archive_path(&temp, "good.bsa");
    let path = parse("textures\\good.dds");

    fs::write(&bad, b"not a BSA").expect("write broken archive");
    write(
        &good,
        &ArchiveSpec::new().file("textures", "good.dds", b"still works"),
    );

    let source = AssetSource::new(temp.path(), vec![bad, good], false);
    assert_eq!(open_bytes(&source, &path), b"still works");
}

/// Builds a textures root with one loose and one archived nested file.
fn textures_fixture(label: &str) -> (TempDir, PathBuf, AssetPath) {
    let temp = TempDir::new(label);
    let archive = archive_path(&temp, "textures.bsa");
    let dir = parse("textures");

    write_loose(&temp, "textures/loose.dds", b"loose");
    write_loose(&temp, "textures/nested/deep.dds", b"nested");
    write(
        &archive,
        &ArchiveSpec::new()
            .file("textures", "archived.dds", b"archived")
            .file("textures\\nested", "inner.dds", b"inner"),
    );

    (temp, archive, dir)
}

#[test]
fn list_merges_loose_files_and_archive_names() {
    let (temp, archive, dir) = textures_fixture("list");

    let source = AssetSource::new(temp.path(), vec![archive], false);
    let listed = source.list(&dir).expect("list textures");

    assert_eq!(
        listed,
        vec![
            parse("textures\\archived.dds"),
            parse("textures\\loose.dds")
        ]
    );
}

#[test]
fn list_recursive_includes_nested_loose_and_archive_files() {
    let (temp, archive, dir) = textures_fixture("list-recursive");

    let source = AssetSource::new(temp.path(), vec![archive], false);
    let listed = source.list_recursive(&dir).expect("list textures");

    assert_eq!(
        listed,
        vec![
            parse("textures\\archived.dds"),
            parse("textures\\loose.dds"),
            parse("textures\\nested\\deep.dds"),
            parse("textures\\nested\\inner.dds")
        ]
    );
}

#[test]
fn locate_reports_archive_metadata() {
    let temp = TempDir::new("locate");
    let archive = archive_path(&temp, "metadata.bsa");
    let path = parse("textures\\meta.dds");

    write(
        &archive,
        &ArchiveSpec::new().file("textures", "meta.dds", b"metadata"),
    );

    let source = AssetSource::new(temp.path(), vec![archive.clone()], false);
    let location = source.locate(&path).expect("located");

    assert_eq!(location.kind, AssetKind::Archived);
    assert_eq!(location.size, 8);
    assert!(!location.compressed);
    assert_eq!(location.archive.as_deref(), Some(archive.as_path()));
    assert_eq!(location.content_flags, Some(0));
}

#[test]
fn reads_an_archive_with_embedded_names() {
    let temp = TempDir::new("embedded");
    let path = parse("textures\\embedded.dds");
    let mut spec = ArchiveSpec::new().file("textures", "embedded.dds", b"embedded path");
    spec.embedded_names = true;

    let source = single_source(&temp, "embedded.bsa", &spec, false);

    assert_eq!(open_bytes(&source, &path), b"embedded path");
}

#[test]
fn rejects_unsupported_versions_and_xbox_archives() {
    let temp = TempDir::new("unsupported");
    let mut spec = ArchiveSpec::new().file("textures", "future.dds", b"future");
    spec.version = 0x69;

    let future = archive_path(&temp, "future.bsa");
    write(&future, &spec);

    let mut xbox_spec = ArchiveSpec::new().file("textures", "xbox.dds", b"xbox");
    xbox_spec.version = 0x68;
    xbox_spec.xbox = true;

    let xbox = archive_path(&temp, "xbox.bsa");
    write(&xbox, &xbox_spec);

    let source = AssetSource::new(temp.path(), vec![future, xbox], false);
    assert!(
        source
            .open(&parse("textures\\future.dds"))
            .expect("open")
            .is_none()
    );
    assert!(
        source
            .open(&parse("textures\\xbox.dds"))
            .expect("open")
            .is_none()
    );
}

#[test]
fn missing_file_is_not_an_error() {
    let temp = TempDir::new("missing");
    let path = parse("textures\\absent.dds");
    let source = AssetSource::new(temp.path(), Vec::new(), true);

    assert!(source.open(&path).expect("open").is_none());
    assert!(!source.exists(&path));
    assert!(source.locate(&path).is_none());
}

#[test]
fn archive_path_converts_to_os_path() {
    let path = parse("textures\\effects\\foo.dds");
    assert_eq!(
        path.to_path_buf(),
        Path::new("textures").join("effects").join("foo.dds")
    );
}
