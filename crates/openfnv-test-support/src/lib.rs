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

/// Builds the eight corners of a box tilted around the game X axis.
#[must_use]
pub fn tilted_box_hull(center: Position, half: Extents, tilt: f32) -> Vec<Position> {
    let (sin, cos) = tilt.sin_cos();
    let mut corners = Vec::with_capacity(8);

    for corner in box_hull(center, half) {
        let y = corner.y - center.y;
        let z = corner.z - center.z;

        corners.push(Position::new(
            corner.x,
            center.y + y * cos - z * sin,
            center.z + y * sin + z * cos,
        ));
    }

    corners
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

/// Returns the minimum and maximum corners enclosing a point iterator.
#[must_use]
pub fn point_bounds(points: impl IntoIterator<Item = Position>) -> (Position, Position) {
    let mut min = Position::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Position::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut any = false;

    for point in points {
        any = true;
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }

    assert!(any, "empty point bounds");

    (min, max)
}

/// Returns whether one bounds box lies inside another expanded by `margin`.
#[must_use]
pub fn bounds_inside(
    inner: (Position, Position),
    outer: (Position, Position),
    margin: f32,
) -> bool {
    let (min, max) = inner;
    let (outer_min, outer_max) = outer;

    min.x >= outer_min.x - margin
        && max.x <= outer_max.x + margin
        && min.y >= outer_min.y - margin
        && max.y <= outer_max.y + margin
        && min.z >= outer_min.z - margin
        && max.z <= outer_max.z + margin
}

/// Asserts corresponding components of two vectors are equal within
/// `tolerance`.
pub fn assert_close_vec(actual: Position, expected: Position, tolerance: f32) {
    assert_close(actual.x, expected.x, tolerance);
    assert_close(actual.y, expected.y, tolerance);
    assert_close(actual.z, expected.z, tolerance);
}

/// Writes `bytes` to a fresh temporary directory and returns both.
#[must_use]
pub fn write_temp(name: &str, bytes: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join(name);
    fs::write(&path, bytes).expect("write temporary file");

    (dir, path)
}

/// Writes several named files into one fresh temporary directory.
///
/// The returned paths follow the input order.
#[must_use]
pub fn write_files(files: &[(&str, &[u8])]) -> (TempDir, Vec<PathBuf>) {
    let dir = tempdir().expect("temp dir");
    let mut paths = Vec::with_capacity(files.len());

    for (name, bytes) in files {
        let path = dir.path().join(name);
        fs::write(&path, bytes).expect("write temporary file");
        paths.push(path);
    }

    (dir, paths)
}
