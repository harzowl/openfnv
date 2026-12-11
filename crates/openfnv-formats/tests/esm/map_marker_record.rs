//! Synthetic map-marker payload tests.

use openfnv_formats::FormId;
use openfnv_formats::esm::Record;

use crate::support as builder;
use crate::support::{lookup, plugin_with};

#[test]
fn parses_a_reference_map_marker() {
    let data = [
        builder::sub(*b"NAME", &0x0001_2345u32.to_le_bytes()),
        builder::sub(*b"DATA", &[0u8; 24]),
        builder::sub(*b"XMRK", &[]),
        builder::sub(*b"FNAM", &[1]),
        builder::sub(*b"FULL", b"Goodsprings\0"),
        builder::sub(*b"TNAM", &3u16.to_le_bytes()),
    ]
    .concat();
    let record = builder::record(*b"REFR", 0, 0, &data);
    let plugin = plugin_with(&record);

    let Record::Reference { reference } = lookup(&plugin, 0) else {
        panic!("expected a REFR record");
    };
    let marker = reference.map_marker.expect("marker");

    assert_eq!(marker.flags, 1);
    assert_eq!(marker.marker_type, 3);
    assert_eq!(
        marker.name.as_ref().map(|name| name.as_str()),
        Some("Goodsprings")
    );
    assert_eq!(reference.base, Some(FormId::from_raw(0x0001_2345)));
}
