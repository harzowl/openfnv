//! Console script primitive command tests.

use bevy::prelude::App;
use openfnv_core::FormId;
use openfnv_data::{Global, GlobalKind, RecordKind};
use openfnv_world::World;

use super::super::{app_with_session, flat_cell};
use super::settings::assert_lines;
use crate::SessionHost;
use openfnv_game::Session;

/// Builds an app with seeded typed globals in the session world.
fn app_with_globals() -> App {
    let (mut world, cell_id) = flat_cell();

    for (raw, name, kind, value) in [
        (0x810, "sShort", GlobalKind::Short, -12.9),
        (0x811, "lLong", GlobalKind::Long, 1234.7),
        (0x812, "fFloat", GlobalKind::Float, 2.5),
        (0x813, "xOther", GlobalKind::Other, 9.0),
    ] {
        let form = world
            .add_form(FormId::from_raw(raw), RecordKind::Global, 0)
            .expect("global form");
        world
            .set_global(
                form,
                Global {
                    data: openfnv_data::GlobalData {
                        editor_id: Some(name.to_string()),
                        value,
                    },
                    kind,
                },
            )
            .expect("global data");
    }

    app_with_session(crate::tests::session_for(world, cell_id, 2))
}

#[test]
fn console_show_prints_floats_with_four_decimals() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines("Show 12.5", &mut host, None, true, &["Value = 12.5000"]);
    assert_lines("TST -2.25", &mut host, None, true, &["Value = -2.2500"]);
    assert_lines("Show", &mut host, None, false, &["Usage: Show <Value>"]);
    assert_lines(
        "Show nope",
        &mut host,
        None,
        false,
        &["Invalid numeric value."],
    );
}

#[test]
fn console_show_vars_lists_globals_in_insertion_order() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    let expected = [
        "--- Global Variables -----------------------------",
        "GameHour = 10.0000",
        "GameDaysPassed = 0.0000",
        "sShort = -12",
        "lLong = 1234",
        "fFloat = 2.5000",
    ];

    assert_lines("ShowVars", &mut host, None, true, &expected);
    assert_lines("player->sv", &mut host, None, true, &expected);
}

#[test]
fn console_show_vars_keeps_order_when_a_global_changes() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();
    let session = host.session.as_mut().expect("session");

    session.with_world_mut(|world| {
        let form = world
            .global_form_by_editor_id("sShort")
            .and_then(|id| world.form(id))
            .expect("sShort form");
        world
            .set_global(
                form,
                Global {
                    data: openfnv_data::GlobalData {
                        editor_id: Some("sShort".to_string()),
                        value: -13.7,
                    },
                    kind: GlobalKind::Short,
                },
            )
            .expect("update");
    });

    let expected = [
        "--- Global Variables -----------------------------",
        "GameHour = 10.0000",
        "GameDaysPassed = 0.0000",
        "sShort = -13",
        "lLong = 1234",
        "fFloat = 2.5000",
    ];

    assert_lines("sv", &mut host, None, true, &expected);
}

#[test]
fn console_toggle_scripts_flips_session_script_processing() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines(
        "tscr",
        &mut host,
        None,
        true,
        &["Script processing disabled."],
    );
    assert!(
        !host
            .session
            .as_ref()
            .expect("session")
            .script_processing_enabled()
    );

    assert_lines(
        "ToggleScripts",
        &mut host,
        None,
        true,
        &["Script processing enabled."],
    );
    assert!(
        host.session
            .as_ref()
            .expect("session")
            .script_processing_enabled()
    );
}

/// Builds a minimal item record for inventory console tests.
fn inventory_item(kind: openfnv_data::ItemKind, name: &str) -> openfnv_data::Item {
    openfnv_data::Item {
        kind,
        editor_id: Some(name.replace(' ', "")),
        name: Some(name.to_string()),
        stats: openfnv_data::ItemStats {
            weight: 1.0,
            value: 10,
            ..openfnv_data::ItemStats::default()
        },
        ..openfnv_data::Item::default()
    }
}

/// Adds one item form to the test world.
fn add_inventory_item(world: &mut World, raw: u32, value: openfnv_data::Item) {
    let form = world
        .add_form(FormId::from_raw(raw), RecordKind::Item, 0)
        .expect("item form");
    world.set_item(form, value).expect("item");
}

/// Adds the biped model form list and armor addon used by the console test.
fn seed_biped_models(world: &mut World) {
    let list_form = world
        .add_form(FormId::from_raw(0x0100_09A0), RecordKind::FormList, 0)
        .expect("list form");
    world
        .set_form_list(
            list_form,
            openfnv_data::FormList {
                editor_id: Some("TestBipedList".to_string()),
                forms: vec![FormId::from_raw(0x0100_09A1)],
            },
        )
        .expect("form list");

    let addon_form = world
        .add_form(FormId::from_raw(0x0100_09A1), RecordKind::ArmorAddon, 0)
        .expect("addon form");
    world
        .set_armor_addon(
            addon_form,
            openfnv_data::ArmorAddon {
                editor_id: Some("TestAddon".to_string()),
                name: Some("Test Addon".to_string()),
            },
        )
        .expect("armor addon");
}

/// Adds the item forms and base container used by the console test.
fn seed_inventory_items(world: &mut World) {
    seed_biped_models(world);

    let mut pistol = inventory_item(openfnv_data::ItemKind::Weapon, "Pistol");
    pistol.value = 500;
    pistol.weight = 5.0;
    pistol.health = 100;
    pistol.non_playable = true;
    pistol.biped_model_list = Some(FormId::from_raw(0x0100_09A0));
    add_inventory_item(world, 0x0100_0900, pistol);

    let mut armor = inventory_item(openfnv_data::ItemKind::Armor, "Leather Armor");
    armor.value = 250;
    armor.weight = 10.0;
    armor.health = 100;
    armor.armor_rating = 10.0;
    armor.armor_dt = 10.0;
    armor.biped_slots = 0x4;
    add_inventory_item(world, 0x0100_0901, armor);
    add_inventory_item(
        world,
        0x0100_0902,
        inventory_item(openfnv_data::ItemKind::Miscellaneous, "Test Item"),
    );
}

/// Adds a base container and one placed crate reference.
fn seed_inventory_container(world: &mut World, cell_id: FormId) {
    let mut crate_item = inventory_item(openfnv_data::ItemKind::Container, "Crate");
    crate_item.value = 0;
    crate_item.weight = 25.0;
    crate_item.contained_items = vec![
        openfnv_data::ContainerEntry {
            item: FormId::from_raw(0x0100_0900),
            values: openfnv_data::ContainerEntryValues { count: 2, extra: 0 },
            owner: None,
            condition: Some(0.75),
        },
        openfnv_data::ContainerEntry {
            item: FormId::from_raw(0x0100_0902),
            values: openfnv_data::ContainerEntryValues { count: 3, extra: 0 },
            owner: None,
            condition: Some(1.0),
        },
    ];
    add_inventory_item(world, 0x0100_0903, crate_item);

    let crate_base = world
        .form(FormId::from_raw(0x0100_0903))
        .expect("crate base");
    let crate_ref = world
        .add_form(FormId::from_raw(0x0100_0904), RecordKind::Reference, 0)
        .expect("crate ref");
    let cell = world.cell_by_id(cell_id).expect("cell");
    world
        .place_reference(
            crate_ref,
            crate_base,
            cell,
            openfnv_data::Reference {
                editor_id: Some("CrateRef".to_string()),
                base: FormId::from_raw(0x0100_0903),
                transform: openfnv_data::Transform::new(
                    openfnv_data::Position::ZERO,
                    openfnv_data::Rotation::ZERO,
                ),

                enable_parent: None,
                teleport: None,
                ..Default::default()
            },
        )
        .expect("crate reference");
}

/// Adds the script and quest that seed the player's inventory.
fn seed_inventory_script(world: &mut World) {
    let script_form = world
        .add_form(FormId::from_raw(0x0100_0910), RecordKind::Script, 0)
        .expect("script form");
    world
        .set_script(script_form, item_script())
        .expect("script");

    let quest_form = world
        .add_form(FormId::from_raw(0x0100_0911), RecordKind::Quest, 0)
        .expect("quest form");
    world
        .set_quest(
            quest_form,
            openfnv_data::Quest {
                editor_id: Some("InventoryQuest".to_string()),
                script: Some(FormId::from_raw(0x0100_0910)),
                flags: 1,
                script_delay: 0.1,
                ..openfnv_data::Quest::default()
            },
        )
        .expect("quest");
}

/// Builds a flat-cell session that runs one inventory script.
fn inventory_session() -> Session {
    let (mut world, cell_id) = flat_cell();
    seed_inventory_items(&mut world);
    seed_inventory_container(&mut world, cell_id);
    seed_inventory_script(&mut world);

    let mut session = crate::tests::session_for(world, cell_id, 2);
    session.step(
        openfnv_game::Input::default(),
        openfnv_core::Seconds::new(0.016),
    );

    session
}

/// Builds a compiled quest script adding and equipping player inventory.
fn item_script() -> openfnv_data::Script {
    use openfnv_test_support::script::{line, ref_arg};

    let mut add_armor = 2u16.to_le_bytes().to_vec();
    add_armor.extend_from_slice(&ref_arg(2));

    let mut count = vec![b'n'];
    count.extend_from_slice(&1i32.to_le_bytes());
    add_armor.extend_from_slice(&count);

    let mut equip = 1u16.to_le_bytes().to_vec();
    equip.extend_from_slice(&ref_arg(2));

    let mut instructions = [
        line(Some(1), 0x1002, &add_armor),
        line(Some(1), 0x10ee, &equip),
    ]
    .concat();
    instructions.extend_from_slice(&line(None, 0x11, &[]));

    let mut block_size = 0i16.to_le_bytes().to_vec();
    block_size.extend_from_slice(&(instructions.len() as u32).to_le_bytes());

    let mut compiled = line(None, 0x1d, &[]);
    compiled.extend_from_slice(&line(None, 0x10, &block_size));
    compiled.extend_from_slice(&instructions);

    openfnv_data::Script {
        editor_id: Some("InventoryScript".to_string()),
        header: openfnv_data::ScriptHeader {
            is_compiled: true,
            is_quest: true,
            data_size: compiled.len() as u32,
            ..openfnv_data::ScriptHeader::default()
        },
        source: None,
        bytecode: compiled,
        variables: Vec::new(),
        references: vec![
            openfnv_data::ScriptReference::Form {
                form: FormId::from_raw(0x0000_0014),
            },
            openfnv_data::ScriptReference::Form {
                form: FormId::from_raw(0x0100_0901),
            },
        ],
    }
}

#[test]
fn console_show_inventory_prints_player_and_container_lines() {
    let mut app = app_with_session(inventory_session());
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines(
        "inv",
        &mut host,
        None,
        true,
        &[
            "Player (00000014) has 1 items:",
            "1 - Leather Armor (01000901) (100,100.00%) - Worn",
        ],
    );
    assert_lines(
        "0x01000904.inv",
        &mut host,
        None,
        true,
        &[
            "Crate (01000904) has 2 items:",
            "2 - Pistol (01000900) (75,75.00%) [CANNOT EQUIP]",
            "  TestBipedList (010009A0)",
            "    Test Addon (010009A1)",
            "3 - Test Item (01000902)",
        ],
    );
}

#[test]
fn console_show_inventory_is_silent_for_empty_inventory() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines("inv", &mut host, None, true, &[]);
}
