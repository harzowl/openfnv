//! OpenFNV save codec, file and naming tests.

use std::path::PathBuf;

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{CellGrid, Rotation, Transform};

use crate::{
    ChangedGlobal, EXTENSION, Header, Place, SaveDocument, SaveError, SaveState, VERSION,
    file_name, format_play_time, list_saves, parse_play_time, read_metadata, read_save,
    saves_directory, scrubbed_name, write_document,
};

/// Test transform shared by the document fixtures.
fn sample_transform() -> Transform {
    Transform::new(
        Position::new(-67_912.0, 3054.0, 8358.0),
        Rotation::new(Radians::new(0.1), Radians::ZERO, Radians::new(2.25)),
    )
}

/// Builds an exterior save document with plugins and changed globals.
fn exterior_document() -> SaveDocument {
    let header = Header::new(3, "Tester", "Goodsprings", 3723);
    let plugins = vec!["FalloutNV.esm".to_string(), "DeadMoney.esm".to_string()];
    let state = SaveState {
        place: Place::Exterior {
            worldspace: FormId::from_raw(0x000d_a726),
            grid: CellGrid { x: -18, y: 0 },
        },
        transform: sample_transform(),
        globals: vec![
            ChangedGlobal {
                form: FormId::from_raw(0x38),
                value: 10.5,
            },
            ChangedGlobal {
                form: FormId::from_raw(0x39),
                value: 1.0,
            },
        ],
    };

    SaveDocument {
        header,
        plugins,
        state,
    }
}

/// Writes a complete document into a temporary path.
fn write_temp(path: &PathBuf, document: &SaveDocument) {
    write_document(path, document).expect("write");
}

#[test]
fn round_trips_the_header_state_and_plugins() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("save.ofsave");
    let document = exterior_document();

    write_temp(&path, &document);

    let loaded = read_save(&path).expect("read");

    assert_eq!(loaded.header, document.header);
    assert_eq!(loaded.plugins, document.plugins);
    assert_eq!(loaded.state, document.state);
    assert_eq!(read_metadata(&path).expect("metadata"), document.header);

    let bytes = std::fs::read(&path).expect("file bytes");

    assert!(bytes.starts_with(b"OPENFNV\0"));
    assert_eq!(&bytes[8..12], &VERSION.to_le_bytes());
    assert_eq!(SaveDocument::from_bytes(&bytes).expect("parse"), document);
}

#[test]
fn round_trips_an_interior_place() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("interior.ofsave");
    let mut document = exterior_document();

    document.state.place = Place::Interior {
        cell: FormId::from_raw(0x0010_3abc),
    };
    document.state.globals.clear();
    write_temp(&path, &document);

    let loaded = read_save(&path).expect("read");

    assert_eq!(loaded.state.place, document.state.place);
    assert_eq!(loaded.state.transform, document.state.transform);
    assert!(loaded.state.globals.is_empty());
}

#[test]
fn formats_and_parses_play_time() {
    assert_eq!(format_play_time(3723), "001.02.03");
    assert_eq!(parse_play_time("001.02.03"), Some(3723));
    assert_eq!(parse_play_time("001.60.00"), None);
    assert_eq!(parse_play_time("bad"), None);
}

#[test]
fn generated_names_are_scrubbed_and_keep_the_extension() {
    assert_eq!(scrubbed_name("a/b:c*\"d"), "a b c 'd");

    let header = Header::new(4, "Courier", "Goodsprings", 65);

    assert_eq!(
        file_name(&header),
        "Save 4   Courier  Goodsprings  00 01 05.ofsave"
    );
    assert_eq!(EXTENSION, "ofsave");
}

#[test]
fn lists_saves_newest_first_and_marks_corrupt_files() {
    let directory = tempfile::tempdir().expect("temp dir");
    let saves = saves_directory(directory.path());

    std::fs::create_dir_all(&saves).expect("saves dir");

    let first = saves.join("one.ofsave");
    let second = saves.join("two.ofsave");
    let corrupt = saves.join("three.ofsave");

    write_temp(&first, &exterior_document());

    let mut document = exterior_document();

    document.header.save_number = 9;
    write_temp(&second, &document);
    std::fs::write(&corrupt, b"not a save").expect("corrupt");
    std::thread::sleep(std::time::Duration::from_millis(10));
    write_temp(&second, &document);

    let entries = list_saves(&saves).expect("list");

    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].path, second);
    assert!(entries.iter().any(|entry| entry.path == first));
    assert!(
        entries
            .iter()
            .any(|entry| entry.path == corrupt && entry.header.is_none())
    );
}

#[test]
fn reports_a_missing_file_and_empty_save_directory() {
    assert!(matches!(
        read_save("/nonexistent/openfnv.ofsave"),
        Err(SaveError::Io { .. })
    ));

    let directory = tempfile::tempdir().expect("temp dir");

    assert!(
        list_saves(&directory.path().join("missing"))
            .expect("list")
            .is_empty()
    );
}

#[test]
fn rejects_bad_magic_version_and_header() {
    let mut bad_magic = exterior_document().to_bytes().expect("bytes");

    bad_magic[0] = b'X';
    assert!(matches!(
        SaveDocument::from_bytes(&bad_magic),
        Err(SaveError::BadMagic)
    ));
    assert!(matches!(
        SaveDocument::from_bytes(b"short"),
        Err(SaveError::TooShort { .. })
    ));

    let mut bad_version = exterior_document().to_bytes().expect("bytes");

    bad_version[8..12].copy_from_slice(&9u32.to_le_bytes());
    assert!(matches!(
        SaveDocument::from_bytes(&bad_version),
        Err(SaveError::UnsupportedVersion { version: 9 })
    ));

    let mut document = exterior_document();

    document.header.save_number = 0;
    assert!(matches!(
        document.to_bytes(),
        Err(SaveError::Malformed { .. })
    ));
}

#[test]
fn rejects_truncated_trailing_and_invalid_state_data() {
    let bytes = exterior_document().to_bytes().expect("bytes");

    for cut in [0, 5, 11, bytes.len() / 2, bytes.len() - 1] {
        assert!(
            SaveDocument::from_bytes(&bytes[..cut]).is_err(),
            "cut at {cut}"
        );
    }

    let mut trailing = bytes;

    trailing.push(0);
    assert!(matches!(
        SaveDocument::from_bytes(&trailing),
        Err(SaveError::Malformed { .. })
    ));

    let mut document = exterior_document();

    document.state.transform.position.x = f32::NAN;
    assert!(matches!(
        document.to_bytes(),
        Err(SaveError::Malformed { .. })
    ));

    let mut document = exterior_document();

    document.header.play_time = "bad".to_string();
    assert!(matches!(
        document.to_bytes(),
        Err(SaveError::Malformed { .. })
    ));
}

#[test]
fn additive_fields_load_with_defaults() {
    #[derive(serde::Serialize)]
    struct OldPayload {
        value: u32,
    }

    #[derive(Debug, serde::Deserialize, PartialEq)]
    struct NewPayload {
        value: u32,

        #[serde(default)]
        added: u32,
    }

    let old = rmp_serde::to_vec_named(&OldPayload { value: 7 }).expect("encode old");
    let new: NewPayload = rmp_serde::from_slice(&old).expect("decode new");

    assert_eq!(new, NewPayload { value: 7, added: 0 });
}
