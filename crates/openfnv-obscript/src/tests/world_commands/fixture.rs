//! Shared synthetic world fixture for reference editing tests.

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{
    Cell as CellData, CellGrid, FormList, Item, ItemKind, LeveledItem, LockData, Named, RecordKind,
    Reference as ReferenceData, Region, RegionPoint, RegionShape, Rotation, Script,
    ScriptReference, Static, Transform, Worldspace,
};
use openfnv_world::World;

mod ownership;

use super::super::scheduler::view;
use super::super::script_with_body;
use crate::ScriptView;
use crate::host::HostAdapter;
use crate::state::SharedState;
use crate::vm::bytecode::FIRST_FUNCTION;
use crate::vm::command;
use crate::vm::locals::Locals;
use openfnv_test_support::script::arguments;

pub(super) const PLAYER: FormId = FormId::from_raw(0x0000_0014);
pub(super) const A: FormId = FormId::from_raw(0x0000_0a00);
pub(super) const B: FormId = FormId::from_raw(0x0000_0a01);
pub(super) const C: FormId = FormId::from_raw(0x0000_0a02);
pub(super) const D: FormId = FormId::from_raw(0x0000_0a03);
pub(super) const CELL_EXT: FormId = FormId::from_raw(0x0000_0900);
pub(super) const CELL_INT: FormId = FormId::from_raw(0x0000_0901);
pub(super) const WORLDSPACE: FormId = FormId::from_raw(0x0000_0800);
pub(super) const LIST: FormId = FormId::from_raw(0x0000_0830);
pub(super) const LEVELED: FormId = FormId::from_raw(0x0000_0831);
pub(super) const ITEM: FormId = FormId::from_raw(0x0000_0820);
pub(super) const WATER_SOURCE: FormId = FormId::from_raw(0x0000_0840);
pub(super) const WATER_TARGET: FormId = FormId::from_raw(0x0000_0841);
pub(super) const REGION: FormId = FormId::from_raw(0x0000_0850);
pub(super) const STATIC_BASE: FormId = FormId::from_raw(0x0000_0810);
pub(super) const PLAYER_BASE: FormId = FormId::from_raw(0x0000_0007);
pub(super) const ACTOR_BASE: FormId = FormId::from_raw(0x0000_0815);
pub(super) const FACTION: FormId = FormId::from_raw(0x0000_0835);
pub(super) const ACTOR_REF: FormId = FormId::from_raw(0x0000_0a04);
pub(super) const OWNED_CELL: FormId = FormId::from_raw(0x0000_0902);
pub(super) const ZERO: FormId = FormId::from_raw(0);

/// Script-reference table indices for fixture forms.
pub(super) struct RefIndex;

impl RefIndex {
    pub(super) const A: u16 = 2;
    pub(super) const B: u16 = 3;
    pub(super) const C: u16 = 4;
    pub(super) const CELL_EXT: u16 = 5;
    pub(super) const CELL_INT: u16 = 6;
    pub(super) const WORLDSPACE: u16 = 7;
    pub(super) const LIST: u16 = 8;
    pub(super) const LEVELED: u16 = 9;
    pub(super) const ITEM: u16 = 10;
    pub(super) const WATER_SOURCE: u16 = 11;
    pub(super) const WATER_TARGET: u16 = 12;
    pub(super) const REGION: u16 = 13;
    pub(super) const STATIC_BASE: u16 = 14;
    pub(super) const ZERO: u16 = 15;
    pub(super) const D: u16 = 16;
    pub(super) const PLAYER_BASE: u16 = 17;
    pub(super) const FACTION: u16 = 18;
    pub(super) const ACTOR_BASE: u16 = 19;
    pub(super) const OWNED_CELL: u16 = 21;
}

fn named(editor_id: &str) -> Named {
    Named {
        editor_id: Some(editor_id.to_string()),
        name: None,
        flags: 0,
    }
}

fn add(world: &mut World, form: FormId, kind: RecordKind, flags: u32) {
    world.add_form(form, kind, flags).expect("form");
}

fn reference(
    base: FormId,
    position: Position,
    rotation: Rotation,
    edits: impl FnOnce(&mut ReferenceData),
) -> ReferenceData {
    let mut value = ReferenceData {
        editor_id: None,
        base,
        transform: Transform::new(position, rotation),

        enable_parent: None,
        teleport: None,
        ..Default::default()
    };
    edits(&mut value);

    value
}

fn place(world: &mut World, id: FormId, cell: FormId, value: ReferenceData) {
    let form = world.form(id).expect("reference form");
    let base = world.form(value.base).expect("reference base");
    let cell = world.cell_by_id(cell).expect("reference cell");
    world
        .place_reference(form, base, cell, value)
        .expect("place reference");
}

fn seed_inventory_forms(world: &mut World) {
    seed_static_and_item(world);
    seed_form_list_and_leveled(world);
}

fn seed_static_and_item(world: &mut World) {
    add(world, STATIC_BASE, RecordKind::Static, 0);

    let stat = world.form(STATIC_BASE).expect("static");
    world
        .set_static(
            stat,
            Static {
                editor_id: Some("TestStatic".to_string()),
                model: None,
                script: None,
            },
        )
        .expect("static data");

    add(world, ITEM, RecordKind::Item, 0);

    let item = world.form(ITEM).expect("item");
    world
        .set_item(
            item,
            Item {
                editor_id: Some("TestPistol".to_string()),
                name: Some("Test Pistol".to_string()),
                kind: ItemKind::Weapon,
                stats: openfnv_data::ItemStats {
                    value: 10,
                    weight: 1.0,
                    health: 100,
                    ..openfnv_data::ItemStats::default()
                },
                ..Item::default()
            },
        )
        .expect("item data");
}

fn seed_form_list_and_leveled(world: &mut World) {
    add(world, LIST, RecordKind::FormList, 0);

    let list = world.form(LIST).expect("list");
    world
        .set_form_list(
            list,
            FormList {
                editor_id: Some("TestList".to_string()),
                forms: vec![STATIC_BASE],
            },
        )
        .expect("form list");

    add(world, LEVELED, RecordKind::LeveledItem, 0);

    let leveled = world.form(LEVELED).expect("leveled");
    world
        .set_leveled_item(
            leveled,
            LeveledItem {
                editor_id: Some("TestLeveled".to_string()),
                ..LeveledItem::default()
            },
        )
        .expect("leveled item");
}

fn seed_cells(world: &mut World) {
    for water in [WATER_SOURCE, WATER_TARGET] {
        add(world, water, RecordKind::Water, 0);
    }

    add(world, WORLDSPACE, RecordKind::Worldspace, 0);

    let space = world.form(WORLDSPACE).expect("worldspace");
    world
        .set_worldspace(
            space,
            Worldspace {
                named: named("Wasteland"),
                ..Worldspace::default()
            },
        )
        .expect("worldspace data");

    add(world, CELL_EXT, RecordKind::Cell, 0);

    let cell = world.form(CELL_EXT).expect("cell");
    world
        .add_cell(
            cell,
            CellData {
                named: named("Goodsprings"),
                grid: Some(CellGrid { x: 0, y: 0 }),
                ..CellData::default()
            },
            Some(space),
        )
        .expect("cell data");

    add(world, CELL_INT, RecordKind::Cell, 0);

    let interior = world.form(CELL_INT).expect("interior");
    world
        .add_cell(
            interior,
            CellData {
                named: named("Saloon"),
                ..CellData::default()
            },
            None,
        )
        .expect("interior data");
}

fn seed_region(world: &mut World) {
    add(world, REGION, RecordKind::Region, 0);

    let region = world.form(REGION).expect("region");
    world
        .set_region(
            region,
            Region {
                editor_id: Some("TestRegion".to_string()),
                worldspace: Some(WORLDSPACE),
                shapes: vec![RegionShape {
                    edge_falloff: 0,
                    points: vec![
                        RegionPoint { x: 0.0, y: 0.0 },
                        RegionPoint { x: 100.0, y: 0.0 },
                        RegionPoint { x: 100.0, y: 100.0 },
                        RegionPoint { x: 0.0, y: 100.0 },
                    ],
                }],
                ..Region::default()
            },
        )
        .expect("region");
}

fn seed_exterior_references(world: &mut World) {
    add(world, A, RecordKind::Reference, 0x400);
    add(world, B, RecordKind::Reference, 0);
    add(world, D, RecordKind::Reference, 0);
    place(
        world,
        A,
        CELL_EXT,
        reference(STATIC_BASE, Position::ZERO, Rotation::ZERO, |value| {
            value.linked_ref = Some(B);
        }),
    );
    place(
        world,
        B,
        CELL_EXT,
        reference(
            STATIC_BASE,
            Position::from_xz(100.0, 0.0),
            Rotation::ZERO,
            |value| {
                value.linked_ref = Some(A);
                value.enable_parent = Some(openfnv_data::EnableParent {
                    parent: A,
                    state: openfnv_data::EnableParentState { opposite: false },
                });
                value.lock = Some(LockData {
                    level: 25,
                    key: None,
                    locked: true,
                    broken_stage: 1,
                });
            },
        ),
    );
    place(
        world,
        D,
        CELL_EXT,
        reference(ITEM, Position::from_xy(0.0, 20.0), Rotation::ZERO, |_| {}),
    );
}

fn seed_interior_reference(world: &mut World) {
    add(world, C, RecordKind::Reference, 0);

    let rotation = Rotation::new(Radians::new(0.0), Radians::new(0.5), Radians::new(1.0));
    place(
        world,
        C,
        CELL_INT,
        reference(
            STATIC_BASE,
            Position::new(10.0, 20.0, 30.0),
            rotation,
            |value| {
                value.metadata.open_by_default = true;
                value.lock = Some(LockData {
                    level: 50,
                    key: None,
                    locked: true,
                    broken_stage: 0,
                });
            },
        ),
    );
}

fn references() -> Vec<ScriptReference> {
    [
        PLAYER,
        A,
        B,
        C,
        CELL_EXT,
        CELL_INT,
        WORLDSPACE,
        LIST,
        LEVELED,
        ITEM,
        WATER_SOURCE,
        WATER_TARGET,
        REGION,
        STATIC_BASE,
        ZERO,
        D,
        PLAYER_BASE,
        FACTION,
        ACTOR_BASE,
        ACTOR_REF,
        OWNED_CELL,
    ]
    .into_iter()
    .map(|form| ScriptReference::Form { form })
    .collect()
}

pub(super) fn fixture() -> WorldFixture {
    let mut world = World::default();
    seed_inventory_forms(&mut world);
    seed_cells(&mut world);
    seed_region(&mut world);
    seed_exterior_references(&mut world);
    seed_interior_reference(&mut world);
    ownership::seed_ownership(&mut world);

    let script = script_with_body(Vec::new(), references());
    let locals = Locals::from_script(&script);
    let mut view = view();
    view.player_cell = Some(CELL_EXT);
    view.frame_delta = 0.1;

    WorldFixture {
        world,
        script,
        locals,
        shared: SharedState::default(),
        view,
    }
}

pub(super) struct WorldFixture {
    pub(super) world: World,
    pub(super) script: Script,
    pub(super) locals: Locals,
    pub(super) shared: SharedState,
    pub(super) view: ScriptView,
}

impl WorldFixture {
    pub(super) fn call(&mut self, index: u16, owner: Option<FormId>, parts: &[Vec<u8>]) -> f64 {
        let encoded = arguments(parts);
        let view = self.view;
        let mut adapter = HostAdapter::timed(&mut self.world, &view, &mut self.shared, 0.5, 1);

        command::call_function(
            FIRST_FUNCTION + index,
            owner,
            &encoded,
            &self.script,
            &self.locals,
            &mut adapter,
        )
        .expect("command")
    }

    pub(super) fn eval(&mut self, index: u16, owner: FormId) -> f64 {
        self.call(index, Some(owner), &[])
    }
}
