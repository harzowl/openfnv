//! Retail-data checks. They run only when `OPENFNV_GAME_DATA_DIR` is set.
//!
//! The path is environment-local and never committed.

use std::path::{Path, PathBuf};

use openfnv_formats::asset::{AssetPath, AssetSource};

/// A static model path as stored in an ESM, relative to `Data\Meshes`.
const ROCK_MODEL: &str = "landscape\\nv_rocks\\nvn_rockcanyon14.nif";

/// A texture path as stored in a NIF, already relative to `Data`.
const ROCK_TEXTURE: &str = "textures\\landscape\\nv_rocks\\NV_RockFormations_01_D.dds";

/// A root-level, zero-size placeholder from the invalidation archive.
const EMPTY_ROOT_FILE: &str = "dummy.dds";

#[test]
fn retail_meshes_and_textures_resolve() {
    let Some(source) = retail_source() else {
        return;
    };

    for raw in [format!("meshes\\{ROCK_MODEL}"), ROCK_TEXTURE.to_string()] {
        let path = AssetPath::parse(&raw).expect("test path should be canonical");

        assert!(source.exists(&path), "missing {raw}");

        let bytes = source
            .open(&path)
            .expect("open should not fail")
            .expect("entry should exist");

        assert!(!bytes.is_empty(), "empty {raw}");
    }

    let empty = AssetPath::parse(EMPTY_ROOT_FILE).expect("root path");
    assert!(
        source.exists(&empty),
        "zero-size root file should be indexed"
    );
    assert!(
        source
            .open(&empty)
            .expect("open root file")
            .is_some_and(|bytes| bytes.is_empty()),
        "root file should resolve to an empty payload"
    );
}

/// Opens the retail asset source when the local data directory is configured.
fn retail_source() -> Option<AssetSource> {
    let root = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let root = PathBuf::from(root);

    Some(AssetSource::new(&root, archives(&root), true))
}

fn archives(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("bsa"))
        })
        .collect();

    paths.sort();
    paths
}

#[test]
fn fade_node_root_rotation_is_ignored() {
    let Some(source) = retail_source() else {
        return;
    };
    let path = AssetPath::parse("meshes\\dungeons\\NV_Goodsprings\\NVGSRmWallExSm.NIF")
        .expect("test path should be canonical");
    let bytes = source
        .open(&path)
        .expect("open should not fail")
        .expect("entry should exist");
    let file = openfnv_formats::nif::NifFile::parse(bytes.to_vec()).expect("NIF parses");
    let root_id = *file.scene().roots.first().expect("NIF has a root");
    let node = file.scene().nodes.get(&root_id).expect("root is a node");

    assert_eq!(
        node.local_transform.rotation,
        openfnv_formats::nif::Matrix3::IDENTITY
    );
}

#[test]
fn retail_lod_settings_and_terrain_chunk_resolve() {
    let Some(source) = retail_source() else {
        return;
    };
    let settings_path =
        AssetPath::parse("lodsettings\\wastelandnv.dlodsettings").expect("settings path");
    let settings_bytes = source
        .open(&settings_path)
        .expect("settings open")
        .expect("settings exist");
    let settings =
        openfnv_formats::terrain::DlodSettings::parse(&settings_bytes).expect("settings parse");

    assert_eq!(
        settings,
        openfnv_formats::terrain::DlodSettings {
            min_level: 4,
            max_level: 32,
            root_level: 128,
            south_west: (-64, -64),
            north_east: (63, 63),
            block_level: 4,
        }
    );

    let chunk_path =
        AssetPath::parse("meshes\\landscape\\lod\\wastelandnv\\wastelandnv.level8.x-24.y0.nif")
            .expect("chunk path");
    let chunk_bytes = source
        .open(&chunk_path)
        .expect("chunk open")
        .expect("chunk exist");
    let file = openfnv_formats::nif::NifFile::parse(chunk_bytes.to_vec()).expect("chunk parse");
    let scene = file.scene();
    let root = scene.roots.first().expect("chunk root");
    let node = scene.nodes.get(root).expect("root node");

    assert!((node.local_transform.translation.x - (-24.0 * 4096.0)).abs() < 0.01);

    let mesh = scene.meshes.values().next().expect("chunk mesh");
    assert!((mesh.bounds.max.x - 32768.0).abs() < 0.01);
    assert!((mesh.bounds.max.y - 32768.0).abs() < 0.01);
    assert!(!mesh.indices.is_empty());
}
