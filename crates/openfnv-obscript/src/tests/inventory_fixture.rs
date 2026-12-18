//! Shared synthetic inventory command fixture.

//! Inventory, equipment and container command tests.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_data::{
    Cell, ContainerEntry, FormList, GameSetting, Item, ItemKind, Reference as ReferenceData,
    Rotation, Script, ScriptReference, Static, Transform,
};
use openfnv_test_support::script::arguments;
use openfnv_world::World;

use super::scheduler::view;
use super::script_with_body;
use crate::ScriptView;
use crate::host::{HostAdapter, inventory_snapshot};
use crate::state::SharedState;
use crate::vm::bytecode::FIRST_FUNCTION;
use crate::vm::command;

pub(super) const PLAYER: FormId = FormId::from_raw(0x0000_0014);
pub(super) const ITEM: FormId = FormId::from_raw(0x0100_0800);
pub(super) const CAPS: FormId = FormId::from_raw(0x0000_000f);
pub(super) const LIGHT: FormId = FormId::from_raw(0x0100_0810);
pub(super) const HEAVY: FormId = FormId::from_raw(0x0100_0811);
pub(super) const WEAPON: FormId = FormId::from_raw(0x0100_0812);
pub(super) const CRATE_BASE: FormId = FormId::from_raw(0x0100_0820);
pub(super) const CRATE: FormId = FormId::from_raw(0x0100_0830);
pub(super) const CRATE_TWO: FormId = FormId::from_raw(0x0100_0831);
pub(super) const LIST: FormId = FormId::from_raw(0x0100_0840);
pub(super) const ITEM_LIST: FormId = FormId::from_raw(0x0100_0841);
pub(super) const DOOR_BASE: FormId = FormId::from_raw(0x0100_0850);
pub(super) const DOOR: FormId = FormId::from_raw(0x0100_0851);

fn item(kind: ItemKind, name: &str, value: i32, weight: f32) -> Item {
    Item {
        editor_id: Some(name.replace(' ', "")),
        name: Some(name.to_string()),
        kind,
        value,
        weight,
        health: 100,
        ..Item::default()
    }
}

fn armor(name: &str, rating: f32, weight: f32, heavy: bool) -> Item {
    let mut value = item(ItemKind::Armor, name, 250, weight);
    value.armor_rating = rating;
    value.armor_dt = 10.0;
    value.biped_slots = 0x0000_0004;
    value.heavy_armor = heavy;

    value
}

fn add_form(world: &mut World, form: FormId, kind: RecordKind) {
    world.add_form(form, kind, 0).expect("form");
}

fn add_item(world: &mut World, form: FormId, value: Item) {
    let handle = world.form(form).expect("item form");
    world.set_item(handle, value).expect("item");
}

fn add_reference(world: &mut World, form: FormId, base: FormId) {
    let cell_form = FormId::from_raw(0x900);

    if world.cell_by_id(cell_form).is_none() {
        add_form(world, cell_form, RecordKind::Cell);

        let handle = world.form(cell_form).expect("cell form");
        world.add_cell(handle, Cell::default(), None).expect("cell");
    }

    let reference_form = world.form(form).expect("reference form");

    let base_handle = world.form(base).expect("base form");
    let cell = world.cell_by_id(cell_form).expect("cell");
    world
        .place_reference(
            reference_form,
            base_handle,
            cell,
            ReferenceData {
                editor_id: Some("TestReference".to_string()),
                base,
                transform: Transform::new(openfnv_data::Position::ZERO, Rotation::ZERO),
                scale: 1.0,
                initially_disabled: false,
                enable_parent: None,
                teleport: None,
                special_render_flags: 0,
            },
        )
        .expect("reference");
}

fn add_setting(world: &mut World, raw: u32, name: &str, value: f32) {
    let form = FormId::from_raw(raw);
    add_form(world, form, RecordKind::GameSetting);

    let handle = world.form(form).expect("setting form");
    world
        .set_game_setting(
            handle,
            GameSetting {
                editor_id: Some(name.to_string()),
                data: value.to_le_bytes().to_vec(),
            },
        )
        .expect("setting");
}

fn add_list(world: &mut World, form: FormId, forms: Vec<FormId>) {
    add_form(world, form, RecordKind::FormList);

    let handle = world.form(form).expect("list form");
    world
        .set_form_list(
            handle,
            FormList {
                editor_id: Some("TestList".to_string()),
                forms,
            },
        )
        .expect("form list");
}

fn container_entry(item: FormId, count: i32, condition: f32) -> ContainerEntry {
    ContainerEntry {
        item,
        count,
        owner: None,
        extra: 0,
        condition: Some(condition),
    }
}

fn seed_item_forms(world: &mut World) {
    for form in [ITEM, CAPS, LIGHT, HEAVY, WEAPON, CRATE_BASE] {
        add_form(world, form, RecordKind::Item);
    }

    add_item(
        world,
        ITEM,
        item(ItemKind::Miscellaneous, "Test Item", 10, 1.0),
    );
    add_item(world, CAPS, item(ItemKind::Miscellaneous, "Caps", 1, 0.0));

    let mut light = armor("Light Armor", 10.0, 10.0, false);
    light.value = 250;
    add_item(world, LIGHT, light);

    let mut heavy = armor("Heavy Armor", 20.0, 20.0, true);
    heavy.value = 500;
    add_item(world, HEAVY, heavy);

    let mut gun = item(ItemKind::Weapon, "Pistol", 500, 5.0);
    gun.health = 100;
    add_item(world, WEAPON, gun);
}

fn seed_container(world: &mut World) {
    let mut container = item(ItemKind::Container, "Crate", 0, 25.0);
    let mut owned = container_entry(ITEM, 3, 0.5);
    owned.owner = Some(FormId::from_raw(0x0100_0999));
    container.contained_items = vec![
        owned,
        container_entry(LIGHT, 1, 1.0),
        container_entry(WEAPON, 2, 1.0),
    ];
    add_item(world, CRATE_BASE, container);
}

fn seed_references(world: &mut World) {
    for form in [CRATE, CRATE_TWO, DOOR] {
        add_form(world, form, RecordKind::Reference);
    }

    add_form(world, DOOR_BASE, RecordKind::Door);

    let door = Static {
        editor_id: Some("TestDoor".to_string()),
        model: Some("door.nif".to_string()),
    };
    let door_handle = world.form(DOOR_BASE).expect("door form");
    world.set_static(door_handle, door).expect("door");

    add_reference(world, CRATE, CRATE_BASE);
    add_reference(world, CRATE_TWO, CRATE_BASE);
    add_reference(world, DOOR, DOOR_BASE);
    add_list(world, LIST, vec![LIGHT, WEAPON]);
    add_list(world, ITEM_LIST, vec![ITEM]);
    add_setting(world, 0x860, "fClothingArmorScale", 0.5);
    add_setting(world, 0x861, "fClothingArmorBase", 2.0);
}

fn fixtures_references() -> Vec<ScriptReference> {
    vec![
        ScriptReference::Form { form: PLAYER },
        ScriptReference::Form { form: ITEM },
        ScriptReference::Form { form: LIGHT },
        ScriptReference::Form { form: WEAPON },
        ScriptReference::Form { form: CRATE },
        ScriptReference::Form { form: LIST },
        ScriptReference::Form { form: CAPS },
        ScriptReference::Form { form: CRATE_TWO },
        ScriptReference::Form { form: DOOR },
        ScriptReference::Form { form: ITEM_LIST },
        ScriptReference::Form { form: HEAVY },
        ScriptReference::Form {
            form: FormId::from_raw(0),
        },
    ]
}

pub(super) fn fixture() -> Fixture {
    let mut world = World::default();
    seed_item_forms(&mut world);
    seed_container(&mut world);
    seed_references(&mut world);

    let script = script_with_body(Vec::new(), fixtures_references());
    let locals = crate::vm::locals::Locals::from_script(&script);

    Fixture {
        world,
        script,
        locals,
        shared: SharedState::default(),
        view: view(),
    }
}

pub(super) struct Fixture {
    pub(super) world: World,
    pub(super) script: Script,
    pub(super) locals: crate::vm::locals::Locals,
    pub(super) shared: SharedState,
    pub(super) view: ScriptView,
}

impl Fixture {
    pub(super) fn call(&mut self, index: u16, owner: Option<FormId>, parts: &[Vec<u8>]) -> f64 {
        let data = arguments(parts);
        let mut host = HostAdapter {
            world: &self.world,
            view: &self.view,
            shared: &mut self.shared,
            seconds_passed: 0.5,
            processor_count: 1,
        };

        command::call_function(
            FIRST_FUNCTION + index,
            owner,
            &data,
            &self.script,
            &self.locals,
            &mut host,
        )
        .expect("command")
    }

    pub(super) fn stacks(&self, owner: FormId) -> Vec<crate::InventoryStack> {
        inventory_snapshot(&self.world, &self.shared, owner)
    }

    pub(super) fn count(&self, owner: FormId, item: FormId) -> i32 {
        self.stacks(owner)
            .iter()
            .filter(|stack| stack.item == item && stack.count > 0)
            .map(|stack| stack.count)
            .sum()
    }
}
