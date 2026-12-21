//! Tests against a locally installed retail plugin.

use std::path::PathBuf;

use crate::installed_plugin_paths;
use crate::plugin::set::PluginSet;

use super::*;

fn retail_add_on_set() -> Option<PluginSet> {
    let data_dir = PathBuf::from(std::env::var_os("OPENFNV_GAME_DATA_DIR")?);
    let base = data_dir.join("FalloutNV.esm");
    let addon = data_dir.join("DeadMoney.esm");

    if !base.is_file() || !addon.is_file() {
        return None;
    }

    Some(PluginSet::open([base, addon]).expect("open plugin set"))
}

#[test]
fn real_add_on_plugin_set_when_available() {
    let Some(set) = retail_add_on_set() else {
        return;
    };
    let addon = set.plugin("DeadMoney.esm").expect("add-on");

    assert_eq!(set.plugins().len(), 2);
    assert_eq!(
        addon.header().master_names().collect::<Vec<_>>(),
        ["FalloutNV.esm"]
    );
    assert_eq!(addon.header().masters[0].size(), 0);

    let reserved = addon
        .records()
        .iter()
        .find(|record| {
            let object_id = record.form_id.object_id();

            object_id != ObjectId::ZERO && object_id.raw() <= 0x7ff
        })
        .expect("reserved record");

    assert_eq!(
        set.resolve("DeadMoney.esm", reserved.form_id)
            .expect("reserved")
            .plugin_id()
            .raw(),
        0
    );

    let owned = addon
        .records()
        .iter()
        .find(|record| record.form_id.plugin_id() == PluginId::from_raw(1))
        .expect("owned record");

    assert_eq!(
        set.resolve("DeadMoney.esm", owned.form_id)
            .expect("owned")
            .plugin_id()
            .raw(),
        1
    );
}

fn retail_plugin() -> Option<Plugin> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;

    Some(Plugin::open(&path).expect("open FalloutNV.esm"))
}

#[test]
#[ignore = "reads every compressed record in the retail plugin"]
fn retail_compressed_record_audit() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let mut inflated = 0;
    let mut rejected = Vec::new();

    for info in plugin.records() {
        if info.flags.is_compressed() {
            match plugin.record_data(info) {
                Ok(_) => inflated += 1,
                Err(_) => rejected.push(info),
            }
        }
    }

    assert_eq!(inflated, 33_178);
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].signature, signature(b"LAND"));
}

#[test]
fn real_plugin_when_available() {
    let Some(plugin) = retail_plugin() else {
        return;
    };

    assert_retail_header(plugin.header());
    assert!(!plugin.groups().is_empty());
    assert!(!plugin.records().is_empty());
    assert_eq!(
        plugin.records().len() + plugin.groups().len(),
        usize::try_from(plugin.header().hedr.record_count).expect("record count")
    );

    let compressed = plugin
        .records()
        .iter()
        .find(|record| record.flags.is_compressed());

    if let Some(info) = compressed {
        assert!(!plugin.record_data(info).expect("decompress").is_empty());
    }
}

#[test]
fn installed_official_addons_follow_retail_file_order() {
    let Some(data_dir) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let data_dir = PathBuf::from(data_dir);

    if !data_dir.join("FalloutNV.esm").is_file() {
        return;
    }

    let installed = installed_plugin_paths(&data_dir).expect("discover installed plugins");
    let names: Vec<String> = installed
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().to_ascii_lowercase())
        .collect();
    let canonical = [
        "FalloutNV.esm",
        "DeadMoney.esm",
        "HonestHearts.esm",
        "OldWorldBlues.esm",
        "LonesomeRoad.esm",
        "GunRunnersArsenal.esm",
        "CaravanPack.esm",
        "ClassicPack.esm",
        "MercenaryPack.esm",
        "TribalPack.esm",
    ];
    let expected: Vec<String> = canonical
        .iter()
        .filter(|name| data_dir.join(name).is_file())
        .map(|name| name.to_ascii_lowercase())
        .collect();

    assert_eq!(names, expected);

    if let Some(index) = names.iter().position(|name| name == "honesthearts.esm") {
        assert_eq!(index, 2, "{names:?}");
    }
}
