//! Debug save codec and file tests.

use openfnv_core::FormId;

use crate::{LEN, SaveError, State};

fn state() -> State {
    State {
        cell: FormId::from_raw(0x000d_aebb),
        position: [-71_680.0, 2048.0, 8368.0],
        rotation: [0.0, 0.0, 1.25],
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
