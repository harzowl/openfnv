use openfnv_formats::FormId;
use openfnv_formats::esm::{FormatError, LoadOrder, Plugin, ResolvedFormId, Signature};

use crate::support as builder;

#[test]
fn resolves_masters_and_the_plugin_itself() {
    let order = addon_order();
    let addon = &order.plugins()[1];

    let from_master = order
        .resolve(addon, FormId::from_raw(0x0000_4321))
        .expect("first master should resolve");
    let own = order
        .resolve(addon, FormId::from_raw(0x0100_1234))
        .expect("the plugin itself should resolve");

    assert_eq!(from_master, ResolvedFormId::from_raw(0x0000_4321));
    assert_eq!(from_master.plugin_index(), 0);
    assert_eq!(own, ResolvedFormId::from_raw(0x0100_1234));
    assert_eq!(own.plugin_index(), 1);
    assert_eq!(own.object_id(), 0x00_1234);
}

#[test]
fn rejects_a_missing_master() {
    let addon = plugin("Addon.esm", &["Missing.esm"]);

    assert!(matches!(
        LoadOrder::new(vec![addon]),
        Err(FormatError::MissingMaster { .. })
    ));
}

#[test]
fn rejects_a_master_after_its_dependent() {
    let base = plugin("Base.esm", &[]);
    let addon = plugin("Addon.esm", &["Base.esm"]);

    assert!(matches!(
        LoadOrder::new(vec![addon, base]),
        Err(FormatError::MasterAfterDependent { .. })
    ));
}

#[test]
fn rejects_duplicate_names_case_insensitively() {
    let first = plugin("Base.esm", &[]);
    let second = plugin("base.esm", &[]);

    assert!(matches!(
        LoadOrder::new(vec![first, second]),
        Err(FormatError::DuplicatePlugin { .. })
    ));
}

#[test]
fn rejects_a_form_id_outside_the_master_list() {
    let order = addon_order();
    let addon = &order.plugins()[1];

    assert!(matches!(
        order.resolve(addon, FormId::from_raw(0x0200_0000)),
        Err(FormatError::UnresolvableFormId { .. })
    ));
}

#[test]
fn rejects_a_plugin_not_in_the_order() {
    let base = plugin("Base.esm", &[]);
    let outsider = plugin("Outsider.esm", &[]);
    let order = LoadOrder::new(vec![base]).expect("single plugin is valid");

    assert!(matches!(
        order.resolve(&outsider, FormId::from_raw(0x0000_1234)),
        Err(FormatError::PluginNotInLoadOrder { .. })
    ));
}

/// Builds a valid base-plus-addon order.
fn addon_order() -> LoadOrder {
    let base = plugin("Base.esm", &[]);
    let addon = plugin("Addon.esm", &["Base.esm"]);

    LoadOrder::new(vec![base, addon]).expect("masters are valid")
}

/// Builds a plugin with a minimal header and master list.
fn plugin(name: &str, masters: &[&str]) -> Plugin {
    let bytes = builder::header(1.34, 0, masters, &[]);

    Plugin::open(name, bytes).expect("synthetic header should parse")
}

#[test]
fn winners_keep_the_last_definition_in_load_order() {
    let base = plugin_with_record("Base.esm", &[], Signature::WEAP, 0x0000_1234);
    let addon = plugin_with_record("Addon.esm", &["Base.esm"], Signature::WEAP, 0x0000_1234);
    let order = LoadOrder::new(vec![base, addon]).expect("masters are valid");

    let winners = order.winners().expect("winners");
    let winner = winners.get(0x0000_1234).expect("winning form");

    assert_eq!(winner.plugin, "Addon.esm");
    assert_eq!(winner.plugin_index, 1);
    assert_eq!(winner.signature, Signature::WEAP);
    assert_eq!(winners.len(), 1);
}

#[test]
fn reordering_two_overrides_changes_the_winner() {
    let forwards = override_order("First.esm", "Second.esm");
    assert_eq!(
        forwards
            .winners()
            .expect("winners")
            .get(0x1234)
            .expect("form")
            .plugin,
        "Second.esm"
    );

    let backwards = override_order("Second.esm", "First.esm");
    assert_eq!(
        backwards
            .winners()
            .expect("winners")
            .get(0x1234)
            .expect("form")
            .plugin,
        "First.esm"
    );
}

/// Builds a base plus two add-ons in the requested override order.
fn override_order(first: &str, second: &str) -> LoadOrder {
    let base = plugin("Base.esm", &[]);
    let first = plugin_with_record(first, &["Base.esm"], Signature::WEAP, 0x0000_1234);
    let second = plugin_with_record(second, &["Base.esm"], Signature::WEAP, 0x0000_1234);

    LoadOrder::new(vec![base, first, second]).expect("order")
}

/// Builds a plugin with one grouped record.
fn plugin_with_record(name: &str, masters: &[&str], signature: Signature, form_id: u32) -> Plugin {
    let record = builder::record(signature.bytes(), 0, form_id, &[]);
    let group = builder::group(0, builder::label(signature.bytes()), &record);
    let bytes = builder::header(1.34, 0, masters, &group);

    Plugin::open(name, bytes).expect("synthetic plugin should parse")
}
