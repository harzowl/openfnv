//! Retail precipitation model tests.

use openfnv_formats_nif::Nif;

use super::{approx, build_system, decode};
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

    assert_eq!(geometry.particle_count.value(), 300);
    assert_eq!(geometry.vertices.len(), 300 * 4);
    approx(geometry.bounds.min.x, -768.0);
    approx(geometry.bounds.max.x, 768.0);
    approx(geometry.bounds.min.y, -768.0);
    approx(geometry.bounds.max.y, 768.0);
    assert!(geometry.bounds.min.z <= 0.0 && geometry.bounds.min.z >= -1.5001);
    assert!(geometry.bounds.max.z >= 0.0 && geometry.bounds.max.z <= 1.5001);

    let speed = (geometry.motion.velocity.x.powi(2)
        + geometry.motion.velocity.y.powi(2)
        + geometry.motion.velocity.z.powi(2))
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
                .value()
        })
        .collect();
    assert_eq!(counts, [225, 375, 225]);
}
