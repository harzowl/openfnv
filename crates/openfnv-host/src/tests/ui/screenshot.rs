//! F12 screenshot and toast tests.

use std::path::{Path, PathBuf};

use super::super::*;
use crate::screenshot::screenshot_path;
use crate::ui::toast::{ToastLifetime, ToastRoot, Toasts};

#[test]
fn screenshot_paths_live_under_the_data_directory() {
    let data = DataDirectory::new(PathBuf::from("/data/openfnv"));
    let directory = data.screenshot_directory();

    assert_eq!(data.path(), Path::new("/data/openfnv"));
    assert_eq!(directory, Path::new("/data/openfnv/screenshots"));
    assert_eq!(
        screenshot_path(&directory, 123, 4),
        Path::new("/data/openfnv/screenshots/OpenFNV-123-4.png")
    );
}

#[test]
fn toasts_spawn_and_expire() {
    let mut app = app();

    app.update();

    let root = marked_entity::<ToastRoot>(&mut app);

    app.world_mut()
        .resource_mut::<Toasts>()
        .push("Screenshot saved");
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(component_count_under::<ToastLifetime>(&mut app, root), 1);

    advance(&mut app, 4.0);

    assert_eq!(component_count_under::<ToastLifetime>(&mut app, root), 0);
}

#[test]
fn f12_creates_screenshot_directory_and_queues_toast() {
    let mut app = app();
    let directory = tempfile::tempdir().expect("temp dir");

    app.insert_resource(DataDirectory::new(directory.path().to_path_buf()));
    app.update();
    press_key(&mut app, KeyCode::F12);

    assert!(directory.path().join("screenshots").is_dir());

    let root = marked_entity::<ToastRoot>(&mut app);
    let texts = texts_under(&mut app, root);

    assert!(
        texts
            .iter()
            .any(|text| text.starts_with("Screenshot saved: OpenFNV-")),
        "{texts:?}"
    );
}
