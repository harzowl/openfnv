//! Debug save codec and file tests.

use std::path::PathBuf;

use openfnv_core::{FormId, Radians};
use openfnv_data::{Position, Rotation, Transform};

use crate::{LEN, SaveError, State, read_state, write_state};

fn state() -> State {
    State {
        cell: FormId::from_raw(0x000d_aebb),
        transform: Transform::new(
            Position::new(-71_680.0, 2048.0, 8368.0),
            Rotation::new(Radians::new(0.0), Radians::new(0.0), Radians::new(1.25)),
        ),
    }
}

#[test]
fn round_trips_through_bytes() {
    let encoded = state().to_bytes();

    assert_eq!(encoded.len(), LEN);
    assert_eq!(State::from_bytes(&encoded).expect("state"), state());
}

#[test]
fn rejects_bad_input() {
    assert!(matches!(
        State::from_bytes(b"short"),
        Err(SaveError::TooShort { .. })
    ));

    let mut bytes = state().to_bytes();
    bytes[0] = b'X';

    assert!(matches!(
        State::from_bytes(&bytes),
        Err(SaveError::BadMagic)
    ));

    let mut bytes = state().to_bytes();
    bytes[6..10].copy_from_slice(&9u32.to_le_bytes());

    assert!(matches!(
        State::from_bytes(&bytes),
        Err(SaveError::UnsupportedVersion { version: 9 })
    ));

    let mut bytes = state().to_bytes();
    bytes.push(0);

    assert!(matches!(
        State::from_bytes(&bytes),
        Err(SaveError::WrongLength { size: 39 })
    ));
}

#[test]
fn round_trips_through_a_file() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path: PathBuf = directory.path().join("debug.sav");

    write_state(&path, state()).expect("write");
    assert_eq!(read_state(&path).expect("read"), state());
}

#[test]
fn reports_a_missing_file() {
    assert!(matches!(
        read_state("/nonexistent/openfnv.sav"),
        Err(SaveError::Io { .. })
    ));
}
