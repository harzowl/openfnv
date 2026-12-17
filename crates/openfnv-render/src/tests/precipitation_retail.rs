//! Retail precipitation model tests.

use openfnv_formats_nif::Nif;

use super::precipitation::{approx, build_system, decode};
use crate::precipitation::geometry::build_geometry;

fn retail_nif(archive_name: &str, inner_path: &str) -> Option<Nif> {
    let archive_file = openfnv_test_support::game_data_file(archive_name)?;
    let bytes = {
        let archive = openfnv_formats_bsa::Archive::open(archive_file).ok()?;
        let path = openfnv_formats_bsa::ArchivePath::parse(inner_path).ok()?;
        let entry = archive.find(&path)?;

        archive.read_entry(entry).ok()?
    };

    Nif::from_bytes(bytes).ok()
}

#[test]
fn builds_the_retail_dlc_rain_models_when_available() {
    let Some(rain) = retail_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain.nif",
    ) else {
        return;
    };
    let system = decode(&rain);
    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count, 300);
    assert_eq!(geometry.vertices.len(), 300 * 4);
    approx(geometry.min_position.x, -768.0);
    approx(geometry.max_position.x, 768.0);
    approx(geometry.min_position.y, -768.0);
    approx(geometry.max_position.y, 768.0);
    assert!(geometry.min_position.z <= 0.0 && geometry.min_position.z >= -1.5001);
    assert!(geometry.max_position.z >= 0.0 && geometry.max_position.z <= 1.5001);

    let speed =
        (geometry.velocity.x.powi(2) + geometry.velocity.y.powi(2) + geometry.velocity.z.powi(2))
            .sqrt();
    approx(speed, 3.0);
    approx(geometry.vertices[0].position.x, -32.0);

    let Some(rain2) = retail_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain2.nif",
    ) else {
        return;
    };
    let model = rain2.parse_precipitation_model().expect("rain2");
    assert_eq!(model.systems.len(), 3);

    let counts: Vec<u16> = model
        .systems
        .iter()
        .enumerate()
        .map(|(index, system)| {
            build_geometry(system, 17 + index as u32)
                .expect("geometry")
                .particle_count
        })
        .collect();
    assert_eq!(counts, [225, 375, 225]);
}
