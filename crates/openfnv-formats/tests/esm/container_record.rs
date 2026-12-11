//! Synthetic container record tests.

use openfnv_formats::FormId;
use openfnv_formats::esm::{ContainerItem, Record};

use crate::support as builder;
use crate::support::{lookup, plugin_with};

#[test]
fn parses_container_items() {
    let mut first = 0x0001_2345u32.to_le_bytes().to_vec();
    first.extend_from_slice(&3i32.to_le_bytes());

    let mut second = 0x0006_7890u32.to_le_bytes().to_vec();
    second.extend_from_slice(&1i32.to_le_bytes());

    let data = [
        builder::sub(*b"EDID", b"TestContainer\0"),
        builder::sub(*b"FULL", b"Test Box\0"),
        builder::sub(*b"MODL", b"clutter\\box.nif\0"),
        builder::sub(*b"CNTO", &first),
        builder::sub(*b"CNTO", &second),
    ]
    .concat();
    let record = builder::record(*b"CONT", 0, 0, &data);
    let plugin = plugin_with(&record);

    let Record::Container { container } = lookup(&plugin, 0) else {
        panic!("expected a CONT record");
    };

    assert_eq!(
        container.editor_id.as_ref().map(|id| id.as_str()),
        Some("TestContainer")
    );
    assert_eq!(
        container.full_name.as_ref().map(|id| id.as_str()),
        Some("Test Box")
    );
    assert_eq!(
        container.model.as_ref().map(|id| id.as_str()),
        Some("clutter\\box.nif")
    );
    assert_eq!(
        container.items,
        vec![
            ContainerItem {
                item: FormId::from_raw(0x0001_2345),
                count: 3,
            },
            ContainerItem {
                item: FormId::from_raw(0x0006_7890),
                count: 1,
            },
        ]
    );
}
