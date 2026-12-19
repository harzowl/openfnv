//! F5/F9 debug quicksave and save/load toast tests.

use super::*;
use crate::ui::toast::ToastRoot;

/// Returns the text lines of active top-right toasts.
fn toast_texts(app: &mut App) -> Vec<String> {
    let root = marked_entity::<ToastRoot>(app);

    texts_under(app, root)
}

/// Asserts one active top-right toast starts with the expected prefix.
pub(super) fn assert_top_right_toast(app: &mut App, root: Entity, prefix: &str) {
    let texts = texts_under(app, root);

    assert!(
        texts.iter().any(|text| text.starts_with(prefix)),
        "missing toast {prefix:?} in {texts:?}"
    );
}

/// Asserts one active top-right toast starts with the expected prefix.
fn assert_toast(app: &mut App, prefix: &str) {
    let texts = toast_texts(app);

    assert!(
        texts.iter().any(|text| text.starts_with(prefix)),
        "missing toast {prefix:?} in {texts:?}"
    );
}

#[test]
fn f5_quicksaves_f9_quickloads_and_shows_toasts() {
    let (mut app, _directory, data) = ready_save_app();
    let saves = data.saves_directory();
    let saved = pose(&app);

    press_key(&mut app, KeyCode::F5);

    assert!(saves.join("quicksave.ofsave").is_file());

    assert_toast(&mut app, "Game saved: quicksave");

    walk_forward(&mut app, 24);

    let moved = pose(&app);
    assert!(
        (moved.transform.position.y - saved.transform.position.y).abs() > 20.0,
        "{moved:?} from {saved:?}"
    );

    press_key(&mut app, KeyCode::F9);

    let restored = pose(&app);
    assert!((restored.transform.position.y - saved.transform.position.y).abs() < 1e-3);

    assert_toast(&mut app, "Game loaded: quicksave");
}

#[test]
fn f9_without_quicksave_shows_failure_toast() {
    let (mut app, _directory, data) = ready_save_app();
    let saves = data.saves_directory();

    press_key(&mut app, KeyCode::F9);

    assert!(!saves.join("quicksave.ofsave").exists());

    assert_toast(&mut app, "Load failed: no quicksave.");
}

#[test]
fn console_save_and_load_show_toasts() {
    let (mut app, _directory, data) = ready_save_app();
    let saves = data.saves_directory();

    press_key(&mut app, KeyCode::Backquote);
    super::console::send_text(&mut app, "save quicktest");
    press_key(&mut app, KeyCode::Enter);

    assert!(saves.join("quicktest.ofsave").is_file());

    assert_toast(&mut app, "Game saved: quicktest");

    super::console::send_text(&mut app, "load quicktest");
    press_key(&mut app, KeyCode::Enter);

    assert_toast(&mut app, "Game loaded: quicktest");
}
