//! Actor fixture data constructors and world seeders.

use super::*;

fn skills() -> Vec<ActorSkill> {
    vec![
        ActorSkill {
            skill: ActorValue::Barter,
            values: openfnv_data::ActorSkillValues {
                value: 20,
                offset: 5,
            },
        },
        ActorSkill {
            skill: ActorValue::Guns,
            values: openfnv_data::ActorSkillValues {
                value: 30,
                offset: 0,
            },
        },
    ]
}

fn player_base() -> ActorBase {
    ActorBase {
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("PlayerBase".to_string()),
            name: Some("Courier".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        configuration: openfnv_data::ActorConfiguration {
            fatigue: 100,
            speed_multiplier: 100,
            base_health: 100,
            ..openfnv_data::ActorConfiguration::default()
        },
        attributes: ActorAttributes {
            strength: 5,
            perception: 5,
            endurance: 5,
            charisma: 5,
            intelligence: 5,
            agility: 5,
            luck: 5,
        },
        relations: openfnv_data::ActorRelations {
            race: Some(RACE_A),
            class: Some(CLASS_A),
            ..openfnv_data::ActorRelations::default()
        },
        ..ActorBase::default()
    }
}

fn actor_a() -> ActorBase {
    ActorBase {
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("ActorA".to_string()),
            name: Some("Actor A".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        configuration: openfnv_data::ActorConfiguration {
            fatigue: 100,
            barter_gold: 300,
            level: 5,
            calc_level_min: 1,
            calc_level_max: 10,
            speed_multiplier: 100,
            disposition: 10,
            base_health: 200,
            ..openfnv_data::ActorConfiguration::default()
        },
        attributes: ActorAttributes {
            strength: 6,
            perception: 5,
            endurance: 5,
            charisma: 5,
            intelligence: 5,
            agility: 5,
            luck: 7,
        },
        skills: skills(),
        relations: openfnv_data::ActorRelations {
            race: Some(RACE_A),
            class: Some(CLASS_A),
            voice_type: Some(VOICE_A),
            ..openfnv_data::ActorRelations::default()
        },
        factions: vec![ActorFaction {
            faction: FACT_A,
            membership: openfnv_data::ActorFactionRank { rank: 1 },
        }],
        ..ActorBase::default()
    }
}

fn actor_b() -> ActorBase {
    ActorBase {
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("ActorB".to_string()),
            name: Some("Actor B".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        configuration: openfnv_data::ActorConfiguration {
            flags: 0x01,
            fatigue: 100,
            level: 3,
            speed_multiplier: 100,
            disposition: -5,
            base_health: 150,
            ..openfnv_data::ActorConfiguration::default()
        },
        relations: openfnv_data::ActorRelations {
            race: Some(RACE_CHILD),
            class: Some(CLASS_B),
            voice_type: Some(VOICE_A),
            ..openfnv_data::ActorRelations::default()
        },
        factions: vec![ActorFaction {
            faction: FACT_B,
            membership: openfnv_data::ActorFactionRank { rank: 0 },
        }],
        ..ActorBase::default()
    }
}

fn creature() -> ActorBase {
    ActorBase {
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("TestCreature".to_string()),
            name: Some("Test Creature".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        configuration: openfnv_data::ActorConfiguration {
            base_health: 80,
            speed_multiplier: 100,
            ..openfnv_data::ActorConfiguration::default()
        },
        creature: openfnv_data::ActorCreature {
            creature_type: Some(6),
            ..openfnv_data::ActorCreature::default()
        },
        ..ActorBase::default()
    }
}

pub(super) fn seed_actor_forms(world: &mut World) {
    seed_actor_bases(world);
    seed_races(world);
    seed_classes(world);
    seed_voices_and_perks(world);
}

fn seed_actor_bases(world: &mut World) {
    add(world, PLAYER_BASE, RecordKind::ActorBase);

    let form = world.form(PLAYER_BASE).expect("player base form");

    world
        .set_actor_base(form, player_base())
        .expect("player base");

    for (id, value) in [
        (NPC_A, actor_a()),
        (NPC_B, actor_b()),
        (CREATURE_BASE, creature()),
    ] {
        add(world, id, RecordKind::ActorBase);

        let form = world.form(id).expect("actor base form");

        world.set_actor_base(form, value).expect("actor base");
    }
}

fn seed_races(world: &mut World) {
    add(world, RACE_A, RecordKind::Race);

    let form = world.form(RACE_A).expect("race form");

    world
        .set_race(
            form,
            Race {
                editor_id: Some("TestRace".to_string()),
                name: Some("Test Race".to_string()),
                flags: 0x01,
                male_voice: Some(VOICE_A),
                female_voice: Some(VOICE_A),
                ..Race::default()
            },
        )
        .expect("race");

    add(world, RACE_CHILD, RecordKind::Race);

    let form = world.form(RACE_CHILD).expect("child race form");

    world
        .set_race(
            form,
            Race {
                editor_id: Some("ChildRace".to_string()),
                name: Some("Child Race".to_string()),
                flags: 0x04,
                male_voice: Some(VOICE_A),
                female_voice: Some(VOICE_A),
                ..Race::default()
            },
        )
        .expect("child race");
}

fn seed_classes(world: &mut World) {
    add(world, CLASS_A, RecordKind::Class);

    let form = world.form(CLASS_A).expect("class form");

    world
        .set_class(
            form,
            Class {
                editor_id: Some("TestClass".to_string()),
                name: Some("Test Class".to_string()),
                tag_skills: vec![ActorValue::Guns, ActorValue::Science],
                ..Class::default()
            },
        )
        .expect("class");

    add(world, CLASS_B, RecordKind::Class);

    let form = world.form(CLASS_B).expect("class b form");

    world
        .set_class(
            form,
            Class {
                editor_id: Some("OtherClass".to_string()),
                name: Some("Other Class".to_string()),
                ..Class::default()
            },
        )
        .expect("class b");
}

fn seed_voices_and_perks(world: &mut World) {
    add(world, VOICE_A, RecordKind::VoiceType);

    let form = world.form(VOICE_A).expect("voice form");

    world
        .set_voice_type(
            form,
            VoiceType {
                editor_id: Some("TestVoice".to_string()),
                allows_default_dialog: true,
                is_female: false,
            },
        )
        .expect("voice");

    add(world, PERK_A, RecordKind::Perk);

    let form = world.form(PERK_A).expect("perk form");

    world
        .set_perk(
            form,
            Perk {
                editor_id: Some("TestPerk".to_string()),
                name: Some("Test Perk".to_string()),
                ranks: 2,
                is_playable: true,
                ..Perk::default()
            },
        )
        .expect("perk");

    add(world, PERK_B, RecordKind::Perk);

    let form = world.form(PERK_B).expect("perk b form");

    world
        .set_perk(
            form,
            Perk {
                editor_id: Some("OtherPerk".to_string()),
                name: Some("Other Perk".to_string()),
                ranks: 1,
                ..Perk::default()
            },
        )
        .expect("perk b");
}

pub(super) fn seed_factions(world: &mut World) {
    add(world, FACT_A, RecordKind::Faction);

    let form = world.form(FACT_A).expect("faction form");

    world
        .set_faction(
            form,
            Faction {
                editor_id: Some("TestFaction".to_string()),
                name: Some("Test Faction".to_string()),
                flags: 0x02,
                relations: vec![FactionRelation {
                    faction: FACT_B,
                    standing: openfnv_data::FactionRelationModifier { modifier: 3 },
                    fight_reaction: FactionReaction::Enemy,
                }],
                ranks: vec![FactionRank {
                    value: 0,
                    male_name: Some("Outsider".to_string()),
                    ..FactionRank::default()
                }],
            },
        )
        .expect("faction");

    add(world, FACT_B, RecordKind::Faction);

    let form = world.form(FACT_B).expect("faction b form");

    world
        .set_faction(
            form,
            Faction {
                editor_id: Some("OtherFaction".to_string()),
                name: Some("Other Faction".to_string()),
                flags: 0,
                relations: vec![FactionRelation {
                    faction: FACT_A,
                    standing: openfnv_data::FactionRelationModifier { modifier: -2 },
                    fight_reaction: FactionReaction::Friend,
                }],
                ranks: Vec::new(),
            },
        )
        .expect("faction b");

    seed_form_list(world);
}

fn seed_form_list(world: &mut World) {
    add(world, KILLER_LIST, RecordKind::FormList);

    let form = world.form(KILLER_LIST).expect("list form");

    world
        .set_form_list(
            form,
            FormList {
                editor_id: Some("KillerList".to_string()),
                forms: vec![PLAYER],
            },
        )
        .expect("list");
}

pub(super) fn seed_world_objects(world: &mut World) {
    add(world, CELL, RecordKind::Cell);

    let form = world.form(CELL).expect("cell form");

    world
        .add_cell(form, CellData::default(), None)
        .expect("cell");

    add(world, STATIC_BASE, RecordKind::Static);

    let form = world.form(STATIC_BASE).expect("static form");

    world
        .set_static(
            form,
            Static {
                editor_id: Some("TestStatic".to_string()),
                model: None,
                script: None,
            },
        )
        .expect("static");

    for (id, base) in [
        (A, NPC_A),
        (B, NPC_B),
        (CREATURE_REF, CREATURE_BASE),
        (STATIC_REF, STATIC_BASE),
    ] {
        add(world, id, RecordKind::Reference);
        place(world, id, base);
    }
}
