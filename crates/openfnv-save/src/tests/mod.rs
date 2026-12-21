//! OpenFNV save codec, file and naming tests.

use std::path::PathBuf;

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{CellGrid, Rotation, Transform};

use crate::{
    ChangedGlobal, Header, LoadedSave, Place, SaveDocument, SaveEntry, SaveError,
    SaveInventoryState, SaveState, SavedInventory, SavedInventoryStack, SavedItemValue,
    SavedReferenceInventory, backup_path, format_play_time, parse_play_time, saves_directory,
    scrubbed_name, write_document,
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
    let header = Header::builder()
        .save_number(3)
        .player_name("Tester")
        .location("Goodsprings")
        .play_time_seconds(3723)
        .build();
    let plugins = vec!["FalloutNV.esm".to_string(), "DeadMoney.esm".to_string()];
    let state = SaveState {
        place: Place::Exterior {
            worldspace: FormId::from_raw(0x000d_a726),
            grid: CellGrid { x: -18, y: 0 },
        },
        transform: sample_transform(),
        inventory: sample_inventory(),
        character: Default::default(),
        script: Default::default(),
        opening: Default::default(),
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

/// Builds sample dynamic inventory state for the document fixture.
fn sample_inventory() -> SaveInventoryState {
    SaveInventoryState {
        inventories: vec![SavedInventory {
            holder: FormId::from_raw(0x0000_0014),
            stacks: vec![SavedInventoryStack {
                item: FormId::from_raw(0x0100_0800),
                count: 2,
                condition: 0.75,
                equipped: true,
                owner: Some(FormId::from_raw(0x0100_0801)),
                leveled_item: Some(FormId::from_raw(0x0100_0802)),
            }],
        }],
        item_values: vec![SavedItemValue {
            item: FormId::from_raw(0x0100_0800),
            value: 999,
        }],
        references: vec![SavedReferenceInventory {
            form: FormId::from_raw(0x0100_0803),
            barter_gold: Some(75),
            merchant_container: Some(FormId::from_raw(0x0100_0804)),
            minimal_use: Some(true),
        }],
        amount_sold_stolen: 50,
        pc_can_use_power_armor: true,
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

    let loaded = LoadedSave::read(&path).expect("read");

    assert_eq!(loaded.header, document.header);
    assert_eq!(loaded.plugins, document.plugins);
    assert_eq!(loaded.state, document.state);
    assert_eq!(Header::read_from(&path).expect("metadata"), document.header);

    let bytes = std::fs::read(&path).expect("file bytes");

    assert!(bytes.starts_with(b"OPENFNV\0"));
    assert_eq!(&bytes[8..12], &SaveDocument::format_version().to_le_bytes());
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

    let loaded = LoadedSave::read(&path).expect("read");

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

    let header = Header::builder()
        .save_number(4)
        .player_name("Courier")
        .location("Goodsprings")
        .play_time_seconds(65)
        .build();

    assert_eq!(
        header.file_name(),
        "Save 4   Courier  Goodsprings  00 01 05.ofsave"
    );
    assert_eq!(SaveDocument::file_extension(), "ofsave");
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

    let entries = SaveEntry::list(&saves).expect("list");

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
        LoadedSave::read("/nonexistent/openfnv.ofsave"),
        Err(SaveError::Io { .. })
    ));

    let directory = tempfile::tempdir().expect("temp dir");

    assert!(
        SaveEntry::list(&directory.path().join("missing"))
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
fn rejects_non_finite_inventory_condition() {
    let mut document = exterior_document();
    document.state.inventory.inventories[0].stacks[0].condition = f32::NAN;

    assert!(matches!(
        document.to_bytes(),
        Err(SaveError::Malformed { .. })
    ));
}

#[test]
fn metadata_stops_after_the_header_prefix() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("prefix.ofsave");
    let document = exterior_document();

    let mut bytes = document.to_bytes().expect("bytes");
    bytes.extend_from_slice(&vec![0xA5; 4096]);
    std::fs::write(&path, &bytes).expect("write corrupt tail");

    assert_eq!(Header::read_from(&path).expect("metadata"), document.header);
    assert!(LoadedSave::read(&path).is_err());
}

#[test]
fn rejects_oversized_header_text() {
    let mut document = exterior_document();
    document.header.player_name = "x".repeat(2048);

    assert!(matches!(
        document.to_bytes(),
        Err(SaveError::Malformed { .. })
    ));
}

#[test]
fn rotates_the_previous_save_to_a_backup_sibling() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("slot.ofsave");
    let mut first = exterior_document();
    let first_value = first.clone();

    write_temp(&path, &first);
    assert!(!backup_path(&path).exists());

    first.header.save_number = 4;
    first.state.transform.position.x = 123.0;
    write_temp(&path, &first);

    let backup = backup_path(&path);
    assert_eq!(
        backup.file_name().and_then(|name| name.to_str()),
        Some("slot.ofsave.bak")
    );
    assert_eq!(
        LoadedSave::read(&backup).expect("backup"),
        loaded(&first_value)
    );
    assert_eq!(LoadedSave::read(&path).expect("current"), loaded(&first));
}

#[test]
fn migrates_each_legacy_wire_version_fixture() {
    let v1 = include_bytes!("../../tests/fixtures/wire-v1.ofsave");
    let migrated = SaveDocument::from_bytes(v1).expect("v1 migration");

    assert_eq!(migrated.header.save_number, 1);
    assert_eq!(migrated.header.play_time, "000.00.00");
    assert_eq!(
        migrated.state.place,
        Place::Interior {
            cell: FormId::from_raw(0x000d_aebb)
        }
    );
    assert_eq!(migrated.state.transform.position.x, -67912.0);
    assert_eq!(migrated.state.transform.rotation.yaw, 2.25);
    assert_eq!(
        read_metadata_from_bytes(v1).expect("v1 metadata"),
        migrated.header
    );

    let v2 = include_bytes!("../../tests/fixtures/wire-v2-ofnvsv.ofsave");
    let migrated = SaveDocument::from_bytes(v2).expect("v2 legacy migration");

    assert_eq!(migrated.header.save_number, 7);
    assert_eq!(migrated.header.player_name, "Legacy Courier");
    assert_eq!(
        migrated.plugins,
        ["FalloutNV.esm".to_string(), "DeadMoney.esm".to_string()]
    );
    assert_eq!(
        migrated.state.place,
        Place::Exterior {
            worldspace: FormId::from_raw(0x000d_a726),
            grid: CellGrid { x: -18, y: 0 },
        }
    );
    assert_eq!(migrated.state.globals.len(), 1);
    assert_eq!(migrated.state.globals[0].form, FormId::from_raw(0x38));
    assert_eq!(
        read_metadata_from_bytes(v2).expect("v2 metadata"),
        migrated.header
    );

    let current = include_bytes!("../../tests/fixtures/wire-v2-messagepack.ofsave");
    let decoded = SaveDocument::from_bytes(current).expect("current v2 fixture");

    assert_eq!(decoded.header.save_number, 3);
    assert_eq!(decoded.header.player_name, "Tester");
    assert_eq!(decoded.plugins.len(), 2);
    assert_eq!(decoded.state.globals.len(), 2);
    assert_eq!(decoded.to_bytes().expect("re-encode"), current);
    assert_eq!(
        read_metadata_from_bytes(current).expect("current metadata"),
        decoded.header
    );
}

#[test]
fn serializes_reads_and_writes_of_one_save_without_torn_files() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("concurrent.ofsave");
    let barrier = std::sync::Barrier::new(4);

    std::thread::scope(|scope| {
        for index in 0..4u32 {
            let barrier = &barrier;
            let path = &path;

            scope.spawn(move || exercise_concurrent_writer(path, index, barrier));
        }
    });

    let loaded = LoadedSave::read(&path).expect("final read");
    let mut expected = exterior_document();
    expected.header.save_number = loaded.header.save_number;

    assert!(loaded.header.save_number > 0);
    assert_eq!(loaded.header, expected.header);
    assert_eq!(loaded.state, expected.state);
    assert_eq!(loaded.plugins, expected.plugins);
    assert!(backup_path(&path).is_file());
}

/// Runs repeated save reads and writes for one concurrent test thread.
fn exercise_concurrent_writer(path: &std::path::Path, index: u32, barrier: &std::sync::Barrier) {
    barrier.wait();

    for round in 0..8u32 {
        let mut document = exterior_document();

        document.header.save_number = index + 1 + round;
        write_document(path, &document).expect("write");

        let loaded = LoadedSave::read(path).expect("read");
        let mut expected = exterior_document();
        expected.header.save_number = loaded.header.save_number;

        assert_eq!(loaded.header, expected.header);
        assert_eq!(loaded.state, expected.state);
        assert_eq!(loaded.plugins, expected.plugins);
    }
}

/// Builds the loaded-save comparison value for one document.
fn loaded(document: &SaveDocument) -> crate::LoadedSave {
    crate::LoadedSave {
        header: document.header.clone(),
        state: document.state.clone(),
        plugins: document.plugins.clone(),
    }
}

/// Reads only metadata from bytes through a temporary save file.
fn read_metadata_from_bytes(bytes: &[u8]) -> Result<Header, SaveError> {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("fixture.ofsave");

    std::fs::write(&path, bytes).expect("fixture write");

    Header::read_from(&path)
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
