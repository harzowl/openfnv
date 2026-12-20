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
    addon.extend_from_slice(&tag(b"MODL", b"armor\\male.nif\0"));
    addon.extend_from_slice(&tag(b"MOD3", b"armor\\female.nif\0"));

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
    let mut acbs = vec![0u8; 24];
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

fn load_plugin(name: &str, bytes: &[u8]) -> World {
    let (_directory, path) = openfnv_test_support::write_temp(name, bytes);
    let set = PluginSet::open([path]).expect("plugin set");
    let mut world = World::new();

    Loader::load_set(&set, &mut world).expect("load");

    world
}

#[test]
fn loads_items_containers_and_form_lists() {
    let world = load_plugin("items.esp", &item_plugin());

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
    assert_eq!(
        (
            addon.name.as_deref(),
            addon.biped_model.as_deref(),
            addon.female_biped_model.as_deref()
        ),
        (
            Some("Test Addon"),
            Some("armor\\male.nif"),
            Some("armor\\female.nif")
        )
    );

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

fn actor_full_record() -> Vec<u8> {
    let mut acbs = vec![0u8; 24];
    acbs[0..4].copy_from_slice(&0x0000_0083u32.to_le_bytes());
    acbs[4..6].copy_from_slice(&95u16.to_le_bytes());
    acbs[6..8].copy_from_slice(&175u16.to_le_bytes());
    acbs[8..10].copy_from_slice(&7i16.to_le_bytes());
    acbs[10..12].copy_from_slice(&1u16.to_le_bytes());
    acbs[12..14].copy_from_slice(&20u16.to_le_bytes());
    acbs[14..16].copy_from_slice(&105u16.to_le_bytes());
    acbs[16..20].copy_from_slice(&12.5f32.to_le_bytes());
    acbs[20..22].copy_from_slice(&4i16.to_le_bytes());
    acbs[22..24].copy_from_slice(&1u16.to_le_bytes());

    let mut data = 180i32.to_le_bytes().to_vec();
    data.extend_from_slice(&[6, 5, 4, 3, 2, 1, 7]);

    let mut dnam = vec![20u8; 14];
    dnam.extend_from_slice(&[5u8; 14]);

    let mut snam = 0x839u32.to_le_bytes().to_vec();
    snam.extend_from_slice(&[2, 0, 0, 0]);

    let mut actor = tag(b"EDID", b"FullActor\0");
    actor.extend_from_slice(&tag(b"FULL", b"Full Actor\0"));
    actor.extend_from_slice(&tag(b"ACBS", &acbs));
    actor.extend_from_slice(&tag(b"DATA", &data));
    actor.extend_from_slice(&tag(b"DNAM", &dnam));
    actor.extend_from_slice(&tag(b"SNAM", &snam));
    actor.extend_from_slice(&tag(b"VTCK", &0x83du32.to_le_bytes()));
    actor.extend_from_slice(&tag(b"RNAM", &0x83au32.to_le_bytes()));
    actor.extend_from_slice(&tag(b"CNAM", &0x83bu32.to_le_bytes()));
    actor.extend_from_slice(&tag(b"INAM", &0x83fu32.to_le_bytes()));
    actor.extend_from_slice(&tag(b"TPLT", &0x836u32.to_le_bytes()));

    record(b"NPC_", 0x836, 0, actor)
}

fn faction_record() -> Vec<u8> {
    let mut xnam = 0x839u32.to_le_bytes().to_vec();
    xnam.extend_from_slice(&3i32.to_le_bytes());
    xnam.extend_from_slice(&3u32.to_le_bytes());

    let mut faction = tag(b"EDID", b"FullFaction\0");
    faction.extend_from_slice(&tag(b"FULL", b"Full Faction\0"));
    faction.extend_from_slice(&tag(b"DATA", &[0x03, 0, 0, 0]));
    faction.extend_from_slice(&tag(b"XNAM", &xnam));
    faction.extend_from_slice(&tag(b"RNAM", &0i32.to_le_bytes()));
    faction.extend_from_slice(&tag(b"MNAM", b"Rank\0"));
    faction.extend_from_slice(&tag(b"FNAM", b"RankFemale\0"));

    record(b"FACT", 0x839, 0, faction)
}

fn race_record() -> Vec<u8> {
    let mut data = vec![0u8; 36];
    data[32..36].copy_from_slice(&0x01u32.to_le_bytes());

    let mut voices = 0x83du32.to_le_bytes().to_vec();
    voices.extend_from_slice(&0x83du32.to_le_bytes());

    let mut race = tag(b"EDID", b"FullRace\0");
    race.extend_from_slice(&tag(b"FULL", b"Full Race\0"));
    race.extend_from_slice(&tag(b"DATA", &data));
    race.extend_from_slice(&tag(b"VTCK", &voices));

    record(b"RACE", 0x83a, 0, race)
}

fn class_record() -> Vec<u8> {
    let mut data = 32u32.to_le_bytes().to_vec();
    data.extend_from_slice(&41u32.to_le_bytes());
    data.extend_from_slice(&44u32.to_le_bytes());
    data.extend_from_slice(&39u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&[0u8; 2]);

    let mut class = tag(b"EDID", b"FullClass\0");
    class.extend_from_slice(&tag(b"DATA", &data));
    class.extend_from_slice(&tag(b"ATTR", &[5, 6, 7, 8, 9, 10, 11]));

    record(b"CLAS", 0x83b, 0, class)
}

fn perk_record() -> Vec<u8> {
    let mut perk = tag(b"EDID", b"FullPerk\0");
    perk.extend_from_slice(&tag(b"FULL", b"Full Perk\0"));
    perk.extend_from_slice(&tag(b"DATA", &[0, 1, 2, 1, 0]));

    record(b"PERK", 0x83c, 0, perk)
}

fn voice_record() -> Vec<u8> {
    let mut voice = tag(b"EDID", b"FullVoice\0");
    voice.extend_from_slice(&tag(b"DNAM", &[0x01]));

    record(b"VTYP", 0x83d, 0, voice)
}

fn death_item_record() -> Vec<u8> {
    let mut list = tag(b"EDID", b"DeathItems\0");
    list.extend_from_slice(&tag(b"LNAM", &0x83fu32.to_le_bytes()));

    record(b"LVLI", 0x83f, 0, list)
}

fn actor_plugin() -> Vec<u8> {
    [
        header(),
        actor_full_record(),
        faction_record(),
        race_record(),
        class_record(),
        perk_record(),
        voice_record(),
        death_item_record(),
    ]
    .concat()
}

#[test]
fn loads_actor_components_and_resolves_actor_links() {
    let plugin = actor_plugin();
    let world = load_plugin("actors.esp", &plugin);
    let actor = world.actor_base_by_form(id(0x836)).expect("actor");

    assert!(actor.is_female());
    assert!(actor.is_essential());
    assert!(!actor.respawns());
    assert!(actor.pc_level_mult);
    assert_eq!(actor.fatigue, 95);
    assert_eq!(actor.barter_gold, 175);
    assert_eq!(actor.base_health, 180);
    assert_eq!(actor.attributes.strength, 6);
    assert_eq!(actor.skills[0].base(), 25);
    assert_eq!(actor.faction_rank(id(0x839)), Some(2));
    assert_eq!(actor.voice_type, Some(id(0x83d)));
    assert_eq!(actor.race, Some(id(0x83a)));
    assert_eq!(actor.class, Some(id(0x83b)));
    assert_eq!(actor.death_item, Some(id(0x83f)));
    assert_eq!(actor.template, Some(id(0x836)));
    assert!((actor.karma - 12.5).abs() < 1e-6);
    assert_eq!(actor.disposition, 4);
}

#[test]
fn loads_actor_related_records_and_form_types() {
    let plugin = actor_plugin();
    let world = load_plugin("actor-related.esp", &plugin);
    let faction = world.faction_by_form(id(0x839)).expect("faction");

    assert!(faction.is_hidden());
    assert!(faction.is_evil());
    assert_eq!(faction.relations[0].faction, id(0x839));
    assert_eq!(faction.relations[0].modifier, 3);
    assert_eq!(
        faction.relations[0].fight_reaction,
        openfnv_data::FactionReaction::Friend
    );
    assert_eq!(faction.rank_title(0, false), Some("Rank"));

    let race = world.race_by_form(id(0x83a)).expect("race");
    assert!(race.is_playable());
    assert_eq!(race.male_voice, Some(id(0x83d)));

    let class = world.class_by_form(id(0x83b)).expect("class");
    assert_eq!(class.tag_skills.len(), 4);
    assert_eq!(class.attributes.luck, 11);

    assert_eq!(
        world.perk_by_form(id(0x83c)).map(|perk| perk.max_rank()),
        Some(2)
    );
    assert!(world.voice_type_by_form(id(0x83d)).is_some());
    assert_eq!(world.form_type_id(id(0x839)), Some(8));
    assert_eq!(world.form_type_signature(id(0x83c)), Some("PERK"));
}
