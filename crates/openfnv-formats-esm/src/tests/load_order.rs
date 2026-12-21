//! Load-order tests: master linking, FormID resolution and reserved IDs.

use tempfile::TempDir;

use openfnv_test_support::{FileSpec, write_files};

use super::synthetic::header;
use crate::plugin::Plugin;
use crate::plugin::library::PluginLibrary;
use crate::plugin::load_order::LoadOrder;
use crate::plugin::set::PluginSet;

use super::*;

fn open_set(files: &[(&str, Vec<u8>)]) -> (TempDir, PluginSet) {
    let borrowed = files
        .iter()
        .map(|(name, bytes)| {
            FileSpec::builder()
                .name(name)
                .bytes(bytes.as_slice())
                .build()
        })
        .collect::<Vec<_>>();
    let temp = openfnv_test_support::write_files(&borrowed);
    let set = PluginSet::open(&temp.paths).expect("open plugin set");

    (temp.directory, set)
}

#[test]
fn resolves_reserved_ids_to_the_base_plugin() {
    let order = LoadOrder::new(vec![
        "FalloutNV.esm".to_string(),
        "DeadMoney.esm".to_string(),
    ])
    .expect("load order");
    let plugin = Plugin::builder()
        .name("DeadMoney.esm")
        .bytes(header(with_masters(&["FalloutNV.esm"])))
        .build()
        .expect("plugin");

    assert_eq!(
        plugin
            .resolve(&order, form(0x0100_00c8))
            .expect("reserved")
            .raw(),
        0x0000_00c8
    );
    assert_eq!(
        plugin
            .resolve(&order, form(0x0100_0000))
            .expect("self")
            .raw(),
        0x0100_0000
    );
    assert_eq!(
        plugin
            .resolve(&order, form(0x0000_00c8))
            .expect("base reserved")
            .raw(),
        0x0000_00c8
    );
}

#[test]
fn plugin_set_resolves_master_and_self() {
    let base = hdr(1, 1, 16);
    let addon = header(HeaderSpec {
        next_object_id: 16,
        ..with_masters(&["FalloutNV.esm"])
    });
    let (_dir, set) = open_set(&[("FalloutNV.esm", base), ("Addon.esp", addon)]);

    assert_eq!(set.plugins().len(), 2);
    assert!(set.plugin("Addon.esp").is_some());
    assert_eq!(
        set.resolve("Addon.esp", form(0x0000_0800))
            .expect("master")
            .plugin_id()
            .raw(),
        0
    );
    assert_eq!(
        set.resolve("Addon.esp", form(0x0100_0800))
            .expect("self")
            .plugin_id()
            .raw(),
        1
    );
}

#[test]
fn plugin_set_links_master_names_case_insensitively() {
    let base = hdr(1, 0, 16);
    let (_dir, set) = open_set(&[
        ("FalloutNV.esm", base),
        ("Addon.esp", header(with_masters(&["falloutnv.ESM"]))),
    ]);

    assert_eq!(
        set.resolve("addon.ESP", form(0x0000_0800))
            .expect("master")
            .plugin_id()
            .raw(),
        0
    );
}

#[test]
fn plugin_set_rejects_a_missing_master() {
    let temp = write_files(&[FileSpec::builder()
        .name("Addon.esp")
        .bytes(&header(with_masters(&["Missing.esm"])))
        .build()]);

    assert!(PluginSet::open(&temp.paths).is_err());
}

#[test]
fn resolves_masters_and_self() {
    let order = LoadOrder::new(vec![
        "FalloutNV.esm".to_string(),
        "DeadMoney.esm".to_string(),
    ])
    .expect("load order");
    let value = HeaderSpec {
        record_count: 1,
        next_object_id: 16,
        ..with_masters(&["FalloutNV.esm"])
    };
    let plugin = Plugin::builder()
        .name("DeadMoney.esm")
        .bytes(header(value))
        .build()
        .expect("plugin");

    assert_eq!(
        plugin
            .resolve(&order, form(0x0000_0800))
            .expect("master")
            .plugin_id()
            .raw(),
        0
    );
    assert_eq!(
        plugin
            .resolve(&order, form(0x0100_0800))
            .expect("self")
            .plugin_id()
            .raw(),
        1
    );
}

#[test]
fn rejects_missing_masters_and_maps_high_bytes_above_the_master_count_to_self() {
    let order = LoadOrder::new(vec![
        "FalloutNV.esm".to_string(),
        "DeadMoney.esm".to_string(),
        "GunRunnersArsenal.esm".to_string(),
    ])
    .expect("load order");
    let header_spec = |masters| HeaderSpec {
        next_object_id: 16,
        masters,
        ..spec(0)
    };
    let plugin = Plugin::builder()
        .name("GunRunnersArsenal.esm")
        .bytes(header(header_spec(vec![("FalloutNV.esm".to_string(), 0)])))
        .build()
        .expect("plugin");

    assert_eq!(
        plugin
            .resolve(&order, form(0x0200_0801))
            .expect("above master count")
            .plugin_id()
            .raw(),
        2
    );
    assert_eq!(
        plugin
            .resolve(&order, form(0x0000_0800))
            .expect("reserved")
            .plugin_id()
            .raw(),
        0
    );

    let plugin = Plugin::builder()
        .name("DeadMoney.esm")
        .bytes(header(header_spec(vec![("Missing.esm".to_string(), 0)])))
        .build()
        .expect("plugin");
    assert!(plugin.resolve(&order, form(0x0000_0800)).is_err());
}

#[test]
fn rejects_duplicate_and_oversized_load_orders() {
    assert!(LoadOrder::new(vec!["a.esp".to_string(), "A.ESP".to_string()]).is_err());

    let names = (0..256).map(|index| format!("{index}.esp")).collect();

    assert!(LoadOrder::new(names).is_err());
}

#[test]
fn plugin_library_opens_bodies_only_when_requested() {
    let base = hdr(1, 1, 16);
    let addon = header(HeaderSpec {
        next_object_id: 16,
        ..with_masters(&["FalloutNV.esm"])
    });
    let borrowed = [
        FileSpec::builder()
            .name("FalloutNV.esm")
            .bytes(base.as_slice())
            .build(),
        FileSpec::builder()
            .name("Addon.esp")
            .bytes(addon.as_slice())
            .build(),
    ];
    let temp = openfnv_test_support::write_files(&borrowed);
    let library = PluginLibrary::open(&temp.paths).expect("library");

    assert_eq!(library.len(), 2);
    assert!(!library.is_empty());
    assert_eq!(
        library.names().collect::<Vec<_>>(),
        ["FalloutNV.esm", "Addon.esp"]
    );
    assert_eq!(
        library.open_index(1).expect("addon body").name(),
        "Addon.esp"
    );
    assert!(library.open_index(2).is_err());
}
