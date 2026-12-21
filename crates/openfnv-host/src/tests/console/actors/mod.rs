//! Console actor, actor-value, faction and death-state tests.

mod death;
mod identity;
mod ownership;
mod social;
mod values;

use openfnv_core::{FormId, Position};
use openfnv_data::{
    ActorBase, ActorFaction, Faction, Perk, Race, RecordKind, Reference as ReferenceData, Rotation,
    Static, Transform, VoiceType,
};
use openfnv_world::World;

use crate::SessionHost;
use crate::tests::console::settings::assert_lines;
use crate::tests::{app_with_session, flat_cell};

const ACTOR_BASE: u32 = 0x0100_0900;
const FACTION: u32 = 0x0100_0901;
const RACE: u32 = 0x0100_0902;
const PERK: u32 = 0x0100_0903;
const ACTOR_REF: u32 = 0x0100_0904;
const STATIC_BASE: u32 = 0x0100_0905;
const STATIC_REF: u32 = 0x0100_0906;
const VOICE: u32 = 0x0100_0907;

fn add(world: &mut World, raw: u32, kind: RecordKind) -> FormId {
    let id = FormId::from_raw(raw);
    world.add_form(id, kind, 0).expect("form");

    id
}

fn place(world: &mut World, cell: FormId, id: FormId, base: FormId) {
    let reference = world.form(id).expect("reference form");
    let base_form = world.form(base).expect("base form");
    let cell_handle = world.cell_by_id(cell).expect("cell");
    let data = ReferenceData {
        transform: Transform::new(Position::ZERO, Rotation::ZERO),
        base,
        editor_id: Some("ConsoleActor".to_string()),
        teleport: None,
        enable_parent: None,

        ..Default::default()
    };

    world
        .place_reference(reference, base_form, cell_handle, data)
        .expect("reference");
}

fn seed_actor_base(world: &mut World) {
    let base = add(world, ACTOR_BASE, RecordKind::ActorBase);
    let handle = world.form(base).expect("base");
    let actor = ActorBase {
        configuration: openfnv_data::ActorConfiguration {
            fatigue: 100,
            base_health: 200,
            speed_multiplier: 100,
            level: 5,
            disposition: 10,
            ..openfnv_data::ActorConfiguration::default()
        },
        identity: openfnv_data::ActorIdentity {
            name: Some("Test Actor".to_string()),
            editor_id: Some("TestActor".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        attributes: openfnv_data::ActorAttributes {
            luck: 7,
            ..openfnv_data::ActorAttributes::default()
        },
        relations: openfnv_data::ActorRelations {
            voice_type: Some(FormId::from_raw(VOICE)),
            race: Some(FormId::from_raw(RACE)),
            ..openfnv_data::ActorRelations::default()
        },
        factions: vec![ActorFaction {
            faction: FormId::from_raw(FACTION),
            membership: openfnv_data::ActorFactionRank { rank: 1 },
        }],
        ..ActorBase::default()
    };
    world.set_actor_base(handle, actor).expect("actor base");
}

fn seed_faction(world: &mut World) {
    let faction = add(world, FACTION, RecordKind::Faction);
    let handle = world.form(faction).expect("faction");
    world
        .set_faction(
            handle,
            Faction {
                editor_id: Some("TestFaction".to_string()),
                name: Some("Test Faction".to_string()),
                flags: 0x02,
                ..Faction::default()
            },
        )
        .expect("faction");
}

fn seed_race_and_voice(world: &mut World) {
    let race = add(world, RACE, RecordKind::Race);
    let handle = world.form(race).expect("race");
    world
        .set_race(
            handle,
            Race {
                editor_id: Some("TestRace".to_string()),
                name: Some("Test Race".to_string()),
                flags: 0x01,
                ..Race::default()
            },
        )
        .expect("race");

    let voice = add(world, VOICE, RecordKind::VoiceType);
    let voice_handle = world.form(voice).expect("voice");
    world
        .set_voice_type(
            voice_handle,
            VoiceType {
                editor_id: Some("TestVoice".to_string()),
                ..VoiceType::default()
            },
        )
        .expect("voice");
}

fn seed_perk(world: &mut World) {
    let perk = add(world, PERK, RecordKind::Perk);
    let handle = world.form(perk).expect("perk");
    world
        .set_perk(
            handle,
            Perk {
                editor_id: Some("TestPerk".to_string()),
                name: Some("Test Perk".to_string()),
                ranks: 2,
                ..Perk::default()
            },
        )
        .expect("perk");
}

fn seed_references(world: &mut World, cell: FormId) {
    add(world, STATIC_BASE, RecordKind::Static);

    let static_handle = world.form(FormId::from_raw(STATIC_BASE)).expect("static");
    world
        .set_static(
            static_handle,
            Static {
                editor_id: Some("ConsoleStatic".to_string()),
                model: None,
                script: None,
            },
        )
        .expect("static");
    add(world, ACTOR_REF, RecordKind::Reference);
    add(world, STATIC_REF, RecordKind::Reference);
    place(
        world,
        cell,
        FormId::from_raw(ACTOR_REF),
        FormId::from_raw(ACTOR_BASE),
    );
    place(
        world,
        cell,
        FormId::from_raw(STATIC_REF),
        FormId::from_raw(STATIC_BASE),
    );
}

fn actor_world() -> (World, FormId) {
    let (mut world, cell) = flat_cell();
    seed_actor_base(&mut world);
    seed_faction(&mut world);
    seed_race_and_voice(&mut world);
    seed_perk(&mut world);
    seed_references(&mut world, cell);

    (world, cell)
}

fn with_actor(run: impl FnOnce(&mut SessionHost)) {
    let (world, cell) = actor_world();
    let mut app = app_with_session(crate::tests::session_for(world, cell, 2));
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    run(&mut host);
}

fn ok_empty(host: &mut SessionHost, line: &str) {
    assert_lines(line, host, None, true, &[]);
}

fn ok_line(host: &mut SessionHost, line: &str, expected: &str) {
    assert_lines(line, host, None, true, &[expected]);
}

fn select_actor(host: &mut SessionHost) {
    ok_empty(host, "prid 01000904");
}
