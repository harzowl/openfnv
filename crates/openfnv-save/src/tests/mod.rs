//! `.fos` container and state codec tests.

use std::path::PathBuf;

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{CellGrid, Rotation, Transform};

use crate::{
    FosFile, Header, MAGIC, MINOR_VERSION, Place, SaveDocument, SaveError, SaveState, VERSION,
    file_name, format_play_time, list_saves, parse_play_time, read_metadata, read_save,
    saves_directory, scrubbed_name, write_document,
};

fn transform() -> Transform {
    Transform::new(
        Position::new(-67_912.0, 3054.0, 8358.0),
        Rotation::new(Radians::new(0.1), Radians::ZERO, Radians::new(2.25)),
    )
}

fn exterior_document() -> SaveDocument {
    let header = Header::new(3, "Tester", "Goodsprings", 3723);
    let plugins = vec!["FalloutNV.esm".to_string(), "DeadMoney.esm".to_string()];
    let state = SaveState {
        place: Place::Exterior {
            worldspace: FormId::from_raw(0x000d_a726),
            grid: CellGrid { x: -18, y: 0 },
        },
        transform: transform(),
        globals: vec![
            (FormId::from_raw(0x38), 10.5),
            (FormId::from_raw(0x39), 1.0),
        ],
    };

    SaveDocument {
        header,
        plugins,
        state,
        screenshot: Vec::new(),
    }
}

fn encode(document: &SaveDocument) -> Vec<u8> {
    document.to_file().expect("file").to_bytes().expect("bytes")
}

fn header_len(bytes: &[u8]) -> usize {
    u32::from_le_bytes([bytes[11], bytes[12], bytes[13], bytes[14]]) as usize
}

fn table_offset(bytes: &[u8]) -> usize {
    let screenshot = 512 * 288 * 3;

    let plugin_offset = 15 + header_len(bytes) + screenshot + 1;

    let plugin_size = u32::from_le_bytes([
        bytes[plugin_offset],
        bytes[plugin_offset + 1],
        bytes[plugin_offset + 2],
        bytes[plugin_offset + 3],
    ]) as usize;
    plugin_offset + 4 + plugin_size
}

#[test]
fn round_trips_the_container_and_domain_state() {
    let directory = tempfile::tempdir().expect("temp dir");

    let path: PathBuf = directory.path().join("save.fos");

    let document = exterior_document();

    write_document(&path, &document).expect("write");

    let loaded = read_save(&path).expect("read");

    assert_eq!(loaded.header, document.header);
    assert_eq!(loaded.plugins, document.plugins);
    assert_eq!(loaded.state, document.state);
    assert_eq!(read_metadata(&path).expect("metadata"), document.header);

    let bytes = std::fs::read(&path).expect("file bytes");
    assert!(bytes.starts_with(MAGIC));

    let parsed = FosFile::parse(&bytes).expect("parse");
    assert_eq!(parsed.minor_version, MINOR_VERSION);
    assert_eq!(parsed.header.version, VERSION);
    assert_eq!(parsed.screenshot.len(), 512 * 288 * 3);
    assert_eq!(parsed.change_forms.len(), 1);
    assert_eq!(parsed.change_forms[0].save_type, 1);
    assert_eq!(parsed.change_forms[0].flags, 2);
    assert_eq!(parsed.globals_after[0].kind, 1000);
    assert_eq!(parsed.worldspaces, [0x000d_a726]);
    assert!(parsed.form_ids.contains(&0x14));
    assert!(parsed.form_ids.contains(&0x38));
}

#[test]
fn round_trips_an_interior_place() {
    let directory = tempfile::tempdir().expect("temp dir");

    let path = directory.path().join("interior.fos");

    let mut document = exterior_document();
    document.state.place = Place::Interior {
        cell: FormId::from_raw(0x0010_3abc),
    };
    document.state.globals.clear();

    write_document(&path, &document).expect("write");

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
        "Save 4   Courier  Goodsprings  00 01 05.fos"
    );
}

#[test]
fn lists_saves_newest_first_and_marks_corrupt_files() {
    let directory = tempfile::tempdir().expect("temp dir");

    let saves = saves_directory(directory.path());
    std::fs::create_dir_all(&saves).expect("saves dir");

    let first = saves.join("one.fos");

    let second = saves.join("two.fos");

    let corrupt = saves.join("three.fos");

    write_document(&first, &exterior_document()).expect("first");

    let mut document = exterior_document();
    document.header.save_number = 9;
    write_document(&second, &document).expect("second");
    std::fs::write(&corrupt, b"not a save").expect("corrupt");
    std::thread::sleep(std::time::Duration::from_millis(10));
    write_document(&second, &document).expect("touch second");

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
        read_save("/nonexistent/openfnv.fos"),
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
fn rejects_bad_magic_version_and_minor_version() {
    let document = exterior_document();

    let bytes = encode(&document);

    let mut bad_magic = bytes.clone();
    bad_magic[0] = b'X';
    assert!(matches!(
        FosFile::parse(&bad_magic),
        Err(SaveError::BadMagic)
    ));
    assert!(matches!(
        FosFile::parse(b"short"),
        Err(SaveError::TooShort { .. })
    ));

    let mut file = document.to_file().expect("file");
    file.header.version = 0x31;

    let mut bad_version = bytes.clone();
    bad_version[15..15 + header_len(&bytes)]
        .copy_from_slice(&file.header.to_pipe().expect("header"));
    assert!(matches!(
        FosFile::parse(&bad_version),
        Err(SaveError::UnsupportedVersion { version: 0x31 })
    ));

    let mut wrong_minor = bytes.clone();

    let screenshot_end = 15 + header_len(&bytes) + 512 * 288 * 3;
    wrong_minor[screenshot_end] = 0x1A;
    assert!(matches!(
        FosFile::parse(&wrong_minor),
        Err(SaveError::UnsupportedMinorVersion { version: 0x1A })
    ));
}

#[test]
fn rejects_truncated_and_trailing_data() {
    let bytes = encode(&exterior_document());

    for cut in [
        5,
        20,
        15 + header_len(&bytes),
        bytes.len() / 2,
        bytes.len() - 1,
    ] {
        assert!(FosFile::parse(&bytes[..cut]).is_err(), "cut at {cut}");
    }

    let mut trailing = bytes.clone();
    trailing.push(0);

    let error = FosFile::parse(&trailing).expect_err("trailing");
    assert!(matches!(error, SaveError::Malformed { .. }), "{error}");
}

#[test]
fn rejects_moved_offsets_and_dirty_table_padding() {
    let bytes = encode(&exterior_document());

    let table = table_offset(&bytes);

    let mut dirty = bytes.clone();
    dirty[table + 0x20] = 1;
    assert!(FosFile::parse(&dirty).is_err());

    let mut moved = bytes.clone();

    let offset = table + 0x0C;

    let value = u32::from_le_bytes([
        moved[offset],
        moved[offset + 1],
        moved[offset + 2],
        moved[offset + 3],
    ]);
    moved[offset..offset + 4].copy_from_slice(&(value + 1).to_le_bytes());
    assert!(FosFile::parse(&moved).is_err());

    let mut long_form = bytes.clone();

    let forms = table + 0x0C;

    let forms_offset = u32::from_le_bytes([
        long_form[forms],
        long_form[forms + 1],
        long_form[forms + 2],
        long_form[forms + 3],
    ]) as usize;
    long_form[forms_offset + 7] = (long_form[forms_offset + 7] & 0x3F) | 0xC0;
    assert!(FosFile::parse(&long_form).is_err());
}

#[test]
fn rejects_a_save_without_a_location_block() {
    let mut file = exterior_document().to_file().expect("file");
    file.globals_before.retain(|entry| entry.kind != 1);

    let bytes = file.to_bytes().expect("bytes");

    let directory = tempfile::tempdir().expect("temp dir");

    let path = directory.path().join("missing.fos");
    std::fs::write(&path, bytes).expect("write");

    assert!(matches!(
        read_save(&path),
        Err(SaveError::MissingData {
            field: "location block"
        })
    ));
}
