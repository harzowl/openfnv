//! Startup error output tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Creates an isolated temporary directory for one test case.
fn temp_case(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("openfnv-startup-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create test directory");

    path
}

/// Runs the app with isolated settings and returns its stderr after a clean failure.
fn run_app(root: &Path, game_data: &Path, data_dir: &Path) -> String {
    let config = root.join("openfnv.toml");
    fs::write(&config, "").expect("write empty config");

    let output = Command::new(env!("CARGO_BIN_EXE_openfnv"))
        .arg("--config")
        .arg(&config)
        .arg("--game-data-dir")
        .arg(game_data)
        .arg("--data-dir")
        .arg(data_dir)
        .output()
        .expect("run openfnv");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(!stderr.contains("panicked at"), "{stderr}");
    assert!(!stderr.contains("panic info"), "{stderr}");

    stderr
}

#[test]
fn missing_game_data_exits_cleanly_without_panic_logs() {
    let root = temp_case("missing-plugin");
    let missing_data = root.join("game-data-missing");
    let stderr = run_app(&root, &missing_data, &root.join("app-data"));
    let _ = fs::remove_dir_all(&root);

    assert!(
        stderr.contains("error: cannot open FalloutNV.esm"),
        "{stderr}"
    );
    assert!(stderr.contains("--game-data-dir"), "{stderr}");
    assert!(
        !stderr.contains(&*missing_data.to_string_lossy()),
        "{stderr}"
    );
}

#[test]
fn unusable_data_directory_exits_cleanly_without_panic_logs() {
    let root = temp_case("bad-data-dir");
    let data_file = root.join("not-a-directory");
    fs::write(&data_file, b"x").expect("write blocking file");

    let stderr = run_app(&root, &root, &data_file);
    let _ = fs::remove_dir_all(&root);

    assert!(
        stderr.contains("error: cannot create log directory"),
        "{stderr}"
    );
}

#[test]
fn invalid_plugin_exits_cleanly_without_host_paths() {
    let root = temp_case("invalid-plugin");
    let game_data = root.join("game-data");
    fs::create_dir_all(&game_data).expect("create game data directory");
    fs::write(
        game_data.join("FalloutNV.esm"),
        include_bytes!("../Cargo.toml"),
    )
    .expect("write invalid plugin");

    let stderr = run_app(&root, &game_data, &root.join("app-data"));
    let _ = fs::remove_dir_all(&root);

    assert!(
        stderr.contains("error: cannot open FalloutNV.esm"),
        "{stderr}"
    );
    assert!(!stderr.contains(&*game_data.to_string_lossy()), "{stderr}");
}

#[test]
fn startup_writes_dated_log_file() {
    let root = temp_case("daily-log");
    let data_dir = root.join("app-data");
    let stderr = run_app(&root, &root.join("game-data-missing"), &data_dir);
    let expected = data_dir.join("logs").join(format!(
        "openfnv-{}.log",
        repo_tools::trace::current_utc_date()
    ));

    assert!(
        expected.is_file(),
        "expected daily log at {}; stderr: {stderr}",
        expected.display()
    );

    let log = fs::read_to_string(&expected).expect("read daily log");

    assert!(log.contains("logging started"), "{log}");

    let _ = fs::remove_dir_all(&root);
}
