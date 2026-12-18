//! Synthetic plugin item, container and form-list loading tests.

use openfnv_formats_esm::PluginSet;
use openfnv_world::World;

use super::deferred::{header, record, tag};
use super::id;
use crate::Loader;

fn script_record() -> Vec<u8> {
    let mut script = tag(b"EDID", b"TestScript\0");
    script.extend_from_slice(&tag(b"SCHR", &[0u8; 20]));

    record(b"SCPT", 0x837, 0, script)
}

fn misc_record() -> Vec<u8> {
    let mut data = 15i32.to_le_bytes().to_vec();
    data.extend_from_slice(&2.5f32.to_le_bytes());

    let mut misc = tag(b"EDID", b"TestItem\0");
    misc.extend_from_slice(&tag(b"FULL", b"Test Item\0"));
    misc.extend_from_slice(&tag(b"DATA", &data));
    misc.extend_from_slice(&tag(b"SCRI", &0x837u32.to_le_bytes()));

    record(b"MISC", 0x830, 0, misc)
}

fn door_record() -> Vec<u8> {
    let mut door = tag(b"EDID", b"TestDoor\0");
    door.extend_from_slice(&tag(b"MODL", b"door.nif\0"));
    door.extend_from_slice(&tag(b"SCRI", &0x837u32.to_le_bytes()));

    record(b"DOOR", 0x838, 0, door)
}

fn container_record() -> Vec<u8> {
    let mut data = vec![0x02, 0, 0, 0];
    data.extend_from_slice(&25.0f32.to_le_bytes());

    let mut cnto = 0x830u32.to_le_bytes().to_vec();
    cnto.extend_from_slice(&2i32.to_le_bytes());

    let mut coed = 0u32.to_le_bytes().to_vec();
    coed.extend_from_slice(&0u32.to_le_bytes());
    coed.extend_from_slice(&0.5f32.to_le_bytes());

    let mut container = tag(b"EDID", b"TestCrate\0");
    container.extend_from_slice(&tag(b"FULL", b"Crate\0"));
    container.extend_from_slice(&tag(b"DATA", &data));
    container.extend_from_slice(&tag(b"CNTO", &cnto));
    container.extend_from_slice(&tag(b"COED", &coed));

    record(b"CONT", 0x831, 0, container)
}

fn form_list_record() -> Vec<u8> {
    let mut list = tag(b"EDID", b"TestList\0");
    list.extend_from_slice(&tag(b"LNAM", &0x830u32.to_le_bytes()));
    list.extend_from_slice(&tag(b"LNAM", &0x833u32.to_le_bytes()));

    record(b"FLST", 0x832, 0, list)
}

fn addon_record() -> Vec<u8> {
    let mut addon = tag(b"EDID", b"TestAddon\0");
    addon.extend_from_slice(&tag(b"FULL", b"Test Addon\0"));

    record(b"ARMA", 0x833, 0, addon)
}

fn armor_record() -> Vec<u8> {
    let mut armor = tag(b"EDID", b"TestArmor\0");
    armor.extend_from_slice(&tag(b"FULL", b"Test Armor\0"));
    armor.extend_from_slice(&tag(b"BIPL", &0x832u32.to_le_bytes()));
    armor.extend_from_slice(&tag(b"SCRI", &0x837u32.to_le_bytes()));

    record(b"ARMO", 0x834, 0, armor)
}

fn leveled_record() -> Vec<u8> {
    let mut lvlo = 1i16.to_le_bytes().to_vec();
    lvlo.extend_from_slice(&0u16.to_le_bytes());
    lvlo.extend_from_slice(&0x830u32.to_le_bytes());
    lvlo.extend_from_slice(&2i16.to_le_bytes());
    lvlo.extend_from_slice(&0u16.to_le_bytes());

    let mut coed = 0x831u32.to_le_bytes().to_vec();
    coed.extend_from_slice(&3u32.to_le_bytes());
    coed.extend_from_slice(&0.75f32.to_le_bytes());

    let mut leveled = tag(b"EDID", b"TestLeveled\0");
    leveled.extend_from_slice(&tag(b"LVLD", &[10]));
    leveled.extend_from_slice(&tag(b"LVLF", &[0x07]));
    leveled.extend_from_slice(&tag(b"LVLO", &lvlo));
    leveled.extend_from_slice(&tag(b"COED", &coed));

    record(b"LVLI", 0x835, 0, leveled)
}

fn actor_record() -> Vec<u8> {
    let mut acbs = vec![0u8; 16];
    acbs[6..8].copy_from_slice(&300u16.to_le_bytes());
    acbs[8..10].copy_from_slice(&5i16.to_le_bytes());

    let mut actor = tag(b"EDID", b"TestActor\0");
    actor.extend_from_slice(&tag(b"FULL", b"Test Actor\0"));
    actor.extend_from_slice(&tag(b"SCRI", &0x837u32.to_le_bytes()));
    actor.extend_from_slice(&tag(b"ACBS", &acbs));

    record(b"NPC_", 0x836, 0, actor)
}

fn item_plugin() -> Vec<u8> {
    [
        header(),
        script_record(),
        misc_record(),
        door_record(),
        container_record(),
        form_list_record(),
        addon_record(),
        armor_record(),
        leveled_record(),
        actor_record(),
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
    assert_eq!(item.script, Some(id(0x837)));

    let door_form = world
        .form(id(0x838))
        .and_then(|form| world.static_data(form));
    assert_eq!(door_form.and_then(|door| door.script), Some(id(0x837)));

    let container = world.item_by_form(id(0x831)).expect("container component");
    assert_eq!(container.contained_items.len(), 1);
    assert_eq!(container.contained_items[0].item, id(0x830));
    assert_eq!(container.contained_items[0].count, 2);
    assert_eq!(container.contained_items[0].condition, Some(0.5));

    let list = world.form_list_by_form(id(0x832)).expect("form list");
    assert_eq!(list.forms, [id(0x830), id(0x833)]);

    let armor = world.item_by_form(id(0x834)).expect("armor");
    assert_eq!(armor.biped_model_list, Some(id(0x832)));
    assert_eq!(armor.script, Some(id(0x837)));

    let addon = world.armor_addon_by_form(id(0x833)).expect("addon");
    assert_eq!(addon.name.as_deref(), Some("Test Addon"));

    let leveled = world.leveled_item_by_form(id(0x835)).expect("leveled item");
    assert_eq!(leveled.chance_none, 10);
    assert_eq!(leveled.flags, 0x07);
    assert_eq!(leveled.entries.len(), 1);
    assert_eq!(leveled.entries[0].item, id(0x830));
    assert_eq!(leveled.entries[0].count, 2);
    assert_eq!(leveled.entries[0].owner, Some(id(0x831)));
    assert_eq!(leveled.entries[0].extra, 3);
    assert_eq!(leveled.entries[0].condition, Some(0.75));

    let actor = world.actor_base_by_form(id(0x836)).expect("actor base");
    assert_eq!(actor.name.as_deref(), Some("Test Actor"));
    assert_eq!(actor.barter_gold, 300);
    assert_eq!(actor.level, 5);
    assert_eq!(actor.script, Some(id(0x837)));
}
