//! Tests against a locally installed retail plugin.

use std::path::PathBuf;

use crate::plugin_set::PluginSet;

use super::*;

#[test]
fn real_add_on_plugin_set_when_available() {
    let Some(data_dir) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let data_dir = PathBuf::from(data_dir);
    let base = data_dir.join("FalloutNV.esm");
    let addon = data_dir.join("DeadMoney.esm");

    if !base.is_file() || !addon.is_file() {
        return;
    }

    let set = PluginSet::open([base, addon]).expect("open plugin set");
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

            object_id != 0 && object_id <= 0x7ff
        })
        .expect("reserved record");

    assert_eq!(
        set.resolve("DeadMoney.esm", reserved.form_id)
            .expect("reserved")
            .plugin_index(),
        0
    );

    let owned = addon
        .records()
        .iter()
        .find(|record| record.form_id.plugin_index() == 1)
        .expect("owned record");

    assert_eq!(
        set.resolve("DeadMoney.esm", owned.form_id)
            .expect("owned")
            .plugin_index(),
        1
    );
}

fn retail_plugin() -> Option<Plugin> {
    let data_dir = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;
    let path = PathBuf::from(data_dir).join("FalloutNV.esm");

    if !path.is_file() {
        return None;
    }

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
        usize::try_from(plugin.header().record_count).expect("record count")
    );

    let compressed = plugin
        .records()
        .iter()
        .find(|record| record.flags.is_compressed());

    if let Some(info) = compressed {
        assert!(!plugin.record_data(info).expect("decompress").is_empty());
    }
}
