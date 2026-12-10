use openfnv_formats::esm::Plugin;

use crate::support as builder;

#[test]
fn arbitrary_bytes_do_not_panic() {
    let mut state = 0x1234_5678_u32;

    for length in 0..600 {
        let bytes = random_bytes(&mut state, length);
        let _ = Plugin::open("Fuzz.esp", bytes);
    }
}

#[test]
fn mutated_plugins_do_not_panic() {
    let record = builder::record(
        *b"STAT",
        0,
        0x0001_0000,
        &builder::sub(*b"MODL", b"meshes\\rock.nif\0"),
    );
    let group = builder::group(0, builder::label(*b"STAT"), &record);
    let base = builder::header(1.34, 0, &[], &group);
    let mut state = 0x9ABC_DEF0_u32;

    for _ in 0..300 {
        let mut bytes = base.clone();
        let index = next(&mut state) as usize % bytes.len();

        if let Some(byte) = bytes.get_mut(index) {
            *byte ^= (next(&mut state) & 0xFF) as u8;
        }

        let _ = Plugin::open("Fuzz.esp", bytes);
    }
}

/// Generates deterministic pseudo-random bytes.
fn random_bytes(state: &mut u32, length: usize) -> Vec<u8> {
    (0..length).map(|_| (next(state) & 0xFF) as u8).collect()
}

/// Small xorshift generator; tests only need repeatability.
fn next(state: &mut u32) -> u32 {
    let mut value = *state;
    value ^= value << 13;
    value ^= value >> 17;
    value ^= value << 5;
    *state = value;
    value
}
