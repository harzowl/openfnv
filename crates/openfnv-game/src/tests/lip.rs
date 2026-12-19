//! Lip-sync decoder and sampling tests.

use crate::{LipError, LipSync, LipWeights, PhonemeChannel};
use openfnv_core::Seconds;

const PHONEMES: usize = 16;
const MODIFIERS: usize = 17;
const FRAME_BYTES: usize = (PHONEMES + MODIFIERS) * 4;
const MAX_DECOMPRESSED_BYTES: usize = 16 * 1024 * 1024;
const MAX_FRAME_COUNT: usize = 1_000_000;

fn frame(phonemes: [f32; PHONEMES], modifiers: [f32; MODIFIERS]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(FRAME_BYTES);

    for value in phonemes.into_iter().chain(modifiers) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes
}

fn payload(frames: &[Vec<u8>], timing: i32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    data.extend_from_slice(&timing.to_le_bytes());

    for frame in frames {
        data.extend_from_slice(frame);
    }

    data
}

fn wrap(version: u32, data: &[u8], compressed: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&version.to_le_bytes());
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&u32::from(compressed).to_le_bytes());

    if compressed {
        compress_into(&mut bytes, data);
    } else {
        bytes.extend_from_slice(data);
    }

    bytes
}

fn compress_into(output: &mut Vec<u8>, data: &[u8]) {
    let mut index = 0;

    while index < data.len() {
        let byte = data[index];

        if byte != 0 {
            output.push(byte);
            index += 1;

            continue;
        }

        let start = index;

        while index < data.len() && data[index] == 0 && index - start < usize::from(u16::MAX) {
            index += 1;
        }

        output.push(0);
        output.extend_from_slice(&((index - start) as u16).to_le_bytes());
    }
}

#[test]
fn decodes_uncompressed_frames_and_samples_interpolated_weights() {
    let first = frame([0.0; PHONEMES], [0.0; MODIFIERS]);
    let mut phones = [0.0f32; PHONEMES];
    phones[0] = 1.0;

    let mut modifiers = [0.0f32; MODIFIERS];
    modifiers[14] = 0.5;

    let second = frame(phones, modifiers);
    let data = payload(&[first, second], -20);
    let lip = LipSync::decode(&wrap(1, &data, false)).expect("decode");

    assert_eq!(lip.frame_count(), 2);
    assert_eq!(lip.timing_value(), -20);
    assert_eq!(lip.weights_at(Seconds::new(0.0)), LipWeights::default());

    let sampled = lip.weights_at(Seconds::new(1.0 / 60.0));
    assert!((sampled.phoneme(PhonemeChannel::Aah) - 0.5).abs() < 0.0001);
    assert!((sampled.modifiers()[14] - 0.25).abs() < 0.0001);
    assert_eq!(lip.weights_at(Seconds::new(1.0)), LipWeights::default());
}

#[test]
fn decodes_zero_run_compressed_payload() {
    let mut phones = [0.0f32; PHONEMES];
    phones[11] = 0.75;

    let mut modifiers = [0.0f32; MODIFIERS];
    modifiers[2] = 0.25;

    let data = payload(&[frame(phones, modifiers)], -1);
    let lip = LipSync::decode(&wrap(1, &data, true)).expect("decode compressed");

    assert_eq!(lip.frame_count(), 1);
    assert!(
        (lip.weights_at(Seconds::new(0.0))
            .phoneme(PhonemeChannel::Oh)
            - 0.75)
            .abs()
            < 0.0001
    );
    assert!((lip.weights_at(Seconds::new(0.0)).modifiers()[2] - 0.25).abs() < 0.0001);
}

#[test]
fn rejects_bad_headers_and_truncated_streams() {
    assert!(matches!(
        LipSync::decode(&[1, 0, 0, 0]),
        Err(LipError::Truncated { .. })
    ));
    assert!(matches!(
        LipSync::decode(&wrap(
            2,
            &payload(&[frame([0.0; PHONEMES], [0.0; MODIFIERS])], 0),
            false
        )),
        Err(LipError::UnsupportedVersion { version: 2 })
    ));
    assert!(matches!(
        LipSync::decode(&wrap(1, &[0, 0, 0, 0], false)),
        Err(LipError::Empty | LipError::Truncated { .. })
    ));
    assert!(matches!(
        LipSync::decode(&wrap(1, &payload(&[], 0), false)),
        Err(LipError::Empty)
    ));
    assert!(matches!(
        LipSync::decode(&[1, 0, 0, 0, 100, 0, 0, 0, 1, 0, 0, 0, 0, 0]),
        Err(LipError::TruncatedCompressed)
    ));
    assert!(matches!(
        LipSync::decode(&wrap(
            1,
            &payload(&[frame([f32::NAN; PHONEMES], [0.0; MODIFIERS])], 0),
            false
        )),
        Err(LipError::NonFiniteWeight { frame: 0 })
    ));
}

#[test]
fn rejects_declared_sizes_and_frame_counts_over_bounds() {
    let mut oversized = vec![1, 0, 0, 0];
    oversized.extend_from_slice(&(MAX_DECOMPRESSED_BYTES as u32 + 1).to_le_bytes());
    oversized.extend_from_slice(&0u32.to_le_bytes());
    assert!(matches!(
        LipSync::decode(&oversized),
        Err(LipError::TooLarge { .. })
    ));

    let mut many = Vec::new();
    many.extend_from_slice(&(MAX_FRAME_COUNT as u32 + 1).to_le_bytes());
    many.extend_from_slice(&0i32.to_le_bytes());
    assert!(matches!(
        LipSync::decode(&wrap(1, &many, false)),
        Err(LipError::TooLarge { .. })
    ));
}

#[test]
fn computes_provisional_jaw_open_from_vowel_channels() {
    let mut phones = [0.0f32; PHONEMES];
    phones[0] = 0.8;
    phones[11] = 0.4;

    let data = payload(&[frame(phones, [0.0; MODIFIERS])], -1);
    let lip = LipSync::decode(&wrap(1, &data, false)).expect("decode");
    let weights = lip.weights_at(Seconds::new(0.0));

    assert!((weights.jaw_open() - 0.8).abs() < 0.0001);
    assert_eq!(LipWeights::default().jaw_open(), 0.0);
}

#[test]
fn rejects_zero_run_that_exceeds_declared_size() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&4u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.push(0);
    bytes.extend_from_slice(&5u16.to_le_bytes());
    assert!(matches!(
        LipSync::decode(&bytes),
        Err(LipError::TooLarge { .. })
    ));
}
