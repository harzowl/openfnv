//! Synthetic plugin item, container and form-list loading tests.

use openfnv_formats_esm::PluginSet;
use openfnv_world::World;

use super::deferred::{header, record, tag};
use super::id;
use crate::Loader;

fn item_plugin() -> Vec<u8> {
    let mut misc_data = 15i32.to_le_bytes().to_vec();
    misc_data.extend_from_slice(&2.5f32.to_le_bytes());

    let mut misc = tag(b"EDID", b"TestItem\0");
    misc.extend_from_slice(&tag(b"FULL", b"Test Item\0"));
    misc.extend_from_slice(&tag(b"DATA", &misc_data));

    let mut container_data = vec![0x02, 0, 0, 0];
    container_data.extend_from_slice(&25.0f32.to_le_bytes());

    let mut cnto = 0x830u32.to_le_bytes().to_vec();
    cnto.extend_from_slice(&2i32.to_le_bytes());

    let mut coed = 0u32.to_le_bytes().to_vec();
    coed.extend_from_slice(&0u32.to_le_bytes());
    coed.extend_from_slice(&0.5f32.to_le_bytes());

    let mut container = tag(b"EDID", b"TestCrate\0");
    container.extend_from_slice(&tag(b"FULL", b"Crate\0"));
    container.extend_from_slice(&tag(b"DATA", &container_data));
    container.extend_from_slice(&tag(b"CNTO", &cnto));
    container.extend_from_slice(&tag(b"COED", &coed));

    let mut list = tag(b"EDID", b"TestList\0");
    list.extend_from_slice(&tag(b"LNAM", &0x830u32.to_le_bytes()));

    [
        header(),
        record(b"MISC", 0x830, 0, misc),
        record(b"CONT", 0x831, 0, container),
        record(b"FLST", 0x832, 0, list),
    ]
    .concat()
}

#[test]
fn loads_items_containers_and_form_lists() {
    let (_directory, path) = openfnv_test_support::write_temp("items.esp", &item_plugin());
    let set = PluginSet::open([path]).expect("plugin set");
    let mut world = World::new();
    Loader::load_set(&set, &mut world).expect("load");

    let item = world.item_by_form(id(0x830)).expect("item component");
    assert_eq!(item.name.as_deref(), Some("Test Item"));
    assert_eq!(item.value, 15);
    assert_eq!(item.weight, 2.5);

    let container = world.item_by_form(id(0x831)).expect("container component");
    assert_eq!(container.contained_items.len(), 1);
    assert_eq!(container.contained_items[0].item, id(0x830));
    assert_eq!(container.contained_items[0].count, 2);
    assert_eq!(container.contained_items[0].condition, Some(0.5));

    let list = world.form_list_by_form(id(0x832)).expect("form list");
    assert_eq!(list.forms, [id(0x830)]);
}
