#![deny(unsafe_code)]

//! Test-only helpers shared by the format crates.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use openfnv_core::{Extents, Position};
use tempfile::{TempDir, tempdir};

pub mod script;

/// Compresses `data` into the four-byte size prefix plus zlib stream used by
/// both BSA and ESM synthetic records.
#[must_use]
pub fn zlib_compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).expect("compress");

    let stream = encoder.finish().expect("finish");
    let mut block = Vec::with_capacity(4 + stream.len());
    block.extend_from_slice(&(data.len() as u32).to_le_bytes());
    block.extend_from_slice(&stream);

    block
}

/// Builds the eight corners of an axis-aligned box in game coordinates.
#[must_use]
pub fn box_hull(center: Position, half: Extents) -> Vec<Position> {
    let mut vertices = Vec::with_capacity(8);

    for x in [-half.x, half.x] {
        for y in [-half.y, half.y] {
            for z in [-half.z, half.z] {
                vertices.push(Position::new(center.x + x, center.y + y, center.z + z));
            }
        }
    }

    vertices
}

/// Returns a file from the retail game data directory when it is available.
///
/// The directory comes from `OPENFNV_GAME_DATA_DIR`; the file must exist.
#[must_use]
pub fn game_data_file(name: &str) -> Option<PathBuf> {
    let directory = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;
    let path = PathBuf::from(directory).join(name);

    path.is_file().then_some(path)
}

/// Asserts two floating-point values are equal within `tolerance`.
pub fn assert_close(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        (actual - expected).abs() < tolerance,
        "{actual} != {expected} within {tolerance}"
    );
}

/// Asserts corresponding components of two vectors are equal within
/// `tolerance`.
pub fn assert_close_vec(actual: Position, expected: Position, tolerance: f32) {
    assert_close(actual.x, expected.x, tolerance);
    assert_close(actual.y, expected.y, tolerance);
    assert_close(actual.z, expected.z, tolerance);
}

/// One temporary file together with the directory that owns its lifetime.
pub struct TempFile {
    /// Temporary directory removed when this value drops.
    pub directory: TempDir,

    /// Path of the written file inside `directory`.
    pub path: PathBuf,
}

/// One named byte payload written into a temporary directory.
pub struct FileSpec<'a> {
    /// File name joined to the temporary directory root.
    pub name: &'a str,

    /// File bytes written to the temporary path.
    pub bytes: &'a [u8],
}

impl<'a> FileSpec<'a> {
    /// Pairs one file name with the bytes to write under it.
    #[must_use]
    pub const fn new(name: &'a str, bytes: &'a [u8]) -> Self {
        Self { name, bytes }
    }
}

/// Several temporary files sharing one owning temporary directory.
pub struct TempFiles {
    /// Temporary directory removed when this value drops.
    pub directory: TempDir,

    /// Written paths in the same order as the input file specs.
    pub paths: Vec<PathBuf>,
}

/// Writes `bytes` to a fresh temporary directory and returns both.
#[must_use]
pub fn write_temp(name: &str, bytes: &[u8]) -> TempFile {
    let directory = tempdir().expect("temp dir");
    let path = directory.path().join(name);
    fs::write(&path, bytes).expect("write temporary file");

    TempFile { directory, path }
}

/// Writes several named files into one fresh temporary directory.
///
/// The returned paths follow the input order.
#[must_use]
pub fn write_files(files: &[FileSpec<'_>]) -> TempFiles {
    let directory = tempdir().expect("temp dir");
    let mut paths = Vec::with_capacity(files.len());

    for file in files {
        let path = directory.path().join(file.name);
        fs::write(&path, file.bytes).expect("write temporary file");
        paths.push(path);
    }

    TempFiles { directory, paths }
}
