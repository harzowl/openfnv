use openfnv_core::{FormId, Position};
use openfnv_data::{
    ActorAttributes, ActorBase, ActorFaction, ActorSkill, ActorValue, Cell as CellData, Class,
    Faction, FactionRank, FactionReaction, FactionRelation, FormList, Perk, Race, RecordKind,
    Reference as ReferenceData, Rotation, Script, ScriptReference, Static, Transform, VoiceType,
};
use openfnv_world::World;

use crate::host::HostAdapter;
use crate::state::SharedState;
use crate::vm::bytecode::FIRST_FUNCTION;
use crate::vm::locals::Locals;
use crate::{ScriptView, vm::command};
use openfnv_test_support::script::{actor_value_arg, arguments};

use super::super::scheduler::view;
use super::super::script_with_body;

mod seed;

const fn id(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

pub(super) const PLAYER: FormId = id(0x0000_0014);
pub(super) const PLAYER_BASE: FormId = id(0x0000_0007);
pub(super) const A: FormId = id(0x0000_0a00);
pub(super) const B: FormId = id(0x0000_0a01);
pub(super) const CREATURE_REF: FormId = id(0x0000_0a02);
pub(super) const STATIC_REF: FormId = id(0x0000_0a03);
pub(super) const NPC_A: FormId = id(0x0000_0820);
pub(super) const NPC_B: FormId = id(0x0000_0821);
pub(super) const CREATURE_BASE: FormId = id(0x0000_0822);
pub(super) const RACE_A: FormId = id(0x0000_0830);
pub(super) const RACE_CHILD: FormId = id(0x0000_0831);
pub(super) const CLASS_A: FormId = id(0x0000_0832);
pub(super) const CLASS_B: FormId = id(0x0000_0833);
pub(super) const VOICE_A: FormId = id(0x0000_0834);
pub(super) const PERK_A: FormId = id(0x0000_0835);
pub(super) const PERK_B: FormId = id(0x0000_0836);
pub(super) const FACT_A: FormId = id(0x0000_0840);
pub(super) const FACT_B: FormId = id(0x0000_0841);
pub(super) const KILLER_LIST: FormId = id(0x0000_0842);
pub(super) const STATIC_BASE: FormId = id(0x0000_0810);
pub(super) const CELL: FormId = id(0x0000_0900);

pub(super) struct RefIndex;

impl RefIndex {
    pub(super) const PLAYER: u16 = 1;
    pub(super) const A: u16 = 2;
    pub(super) const B: u16 = 3;
    pub(super) const NPC: u16 = 5;
    pub(super) const CREATURE: u16 = 7;
    pub(super) const RACE: u16 = 8;
    pub(super) const CLASS: u16 = 10;
    pub(super) const VOICE: u16 = 12;
    pub(super) const PERKONE: u16 = 13;
    pub(super) const PERKTWO: u16 = 14;
    pub(super) const FACTIONONE: u16 = 15;
    pub(super) const FACTIONTWO: u16 = 16;
    pub(super) const KILLERLIST: u16 = 17;
    pub(super) const STATIC: u16 = 18;
}

pub(super) fn value_arg(value: ActorValue) -> Vec<u8> {
    actor_value_arg(u16::from(value.index()))
}

fn add(world: &mut World, form: FormId, kind: RecordKind) {
    world.add_form(form, kind, 0).expect("form");
}

fn place(world: &mut World, id: FormId, base: FormId) {
    let reference = world.form(id).expect("reference form");
    let base_handle = world.form(base).expect("base form");
    let cell = world.cell_by_id(CELL).expect("cell");
    let data = ReferenceData {
        base,
        editor_id: None,
        transform: Transform::new(Position::ZERO, Rotation::ZERO),
        scale: 1.0,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
        ..ReferenceData::default()
    };

    world
        .place_reference(reference, base_handle, cell, data)
        .expect("reference");
}

fn references() -> Vec<ScriptReference> {
    [
        PLAYER,
        A,
        B,
        CREATURE_REF,
        NPC_A,
        NPC_B,
        CREATURE_BASE,
        RACE_A,
        RACE_CHILD,
        CLASS_A,
        CLASS_B,
        VOICE_A,
        PERK_A,
        PERK_B,
        FACT_A,
        FACT_B,
        KILLER_LIST,
        STATIC_BASE,
        STATIC_REF,
    ]
    .into_iter()
    .map(|id| ScriptReference::Form { form: id })
    .collect()
}

pub(super) fn fixture() -> ActorFixture {
    let mut world = World::default();
    seed::seed_actor_forms(&mut world);
    seed::seed_factions(&mut world);
    seed::seed_world_objects(&mut world);

    let script = script_with_body(vec![], references());
    let locals = Locals::from_script(&script);
    let mut view = view();
    view.game_time = openfnv_core::GameTime::from_hours(10.0);
    view.player_cell = Some(CELL);

    ActorFixture {
        view,
        shared: SharedState::default(),
        locals,
        script,
        world,
    }
}

pub(super) struct ActorFixture {
    pub(super) view: ScriptView,
    pub(super) shared: SharedState,
    pub(super) locals: Locals,
    pub(super) script: Script,
    pub(super) world: World,
}

impl ActorFixture {
    pub(super) fn call(&mut self, index: u16, owner: Option<FormId>, parts: &[Vec<u8>]) -> f64 {
        let args = arguments(parts);
        let view = self.view;
        let script = &self.script;
        let locals = &self.locals;
        let mut adapter = HostAdapter {
            world: &mut self.world,
            view: &view,
            shared: &mut self.shared,
            seconds_passed: 0.5,
            processor_count: 1,
        };
        let result = command::call_function(
            FIRST_FUNCTION + index,
            owner,
            &args,
            script,
            locals,
            &mut adapter,
        );

        result.expect("command")
    }

    pub(super) fn eval(&mut self, index: u16, owner: FormId) -> f64 {
        let owner = Some(owner);

        self.call(index, owner, &[])
    }

    pub(super) fn assert_eval(&mut self, index: u16, owner: FormId, expected: f64) {
        assert_eq!(self.eval(index, owner), expected);
    }

    pub(super) fn assert_call(
        &mut self,
        index: u16,
        owner: Option<FormId>,
        parts: &[Vec<u8>],
        expected: f64,
    ) {
        assert_eq!(self.call(index, owner, parts), expected);
    }

    pub(super) fn value(&mut self, owner: FormId, value: ActorValue) -> f64 {
        self.call(0x00e, Some(owner), &[value_arg(value)])
    }

    pub(super) fn base_value(&mut self, owner: FormId, value: ActorValue) -> f64 {
        self.call(0x115, Some(owner), &[value_arg(value)])
    }

    pub(super) fn perfect_value(&mut self, owner: FormId, value: ActorValue) -> f64 {
        self.call(0x1ef, Some(owner), &[value_arg(value)])
    }
}
