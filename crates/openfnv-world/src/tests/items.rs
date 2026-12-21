//! Inventory item, container and form-list component tests.

use openfnv_core::FormId;
use openfnv_data::{
    ActorBase, ArmorAddon, ContainerEntry, FormList, Item, ItemKind, LeveledItem, LeveledItemEntry,
    RecordKind, Script, Static,
};

use super::{add, id, reference_value, world_with_cell};
use crate::{World, WorldError};

fn item(kind: ItemKind, value: i32) -> Item {
    Item {
        editor_id: Some("TestItem".to_string()),
        name: Some("Test Item".to_string()),
        kind,
        stats: openfnv_data::ItemStats {
            value,
            weight: 1.5,
            health: 100,
            ..openfnv_data::ItemStats::default()
        },
        ..Item::default()
    }
}

#[test]
fn stores_items_and_base_container_entries() {
    let mut world = World::new();
    let item_form = add(&mut world, 0x800, RecordKind::Item);
    let container_form = add(&mut world, 0x801, RecordKind::Item);
    let mut container = item(ItemKind::Container, 25);
    container.contained_items.push(ContainerEntry {
        item: id(0x800),
        values: openfnv_data::ContainerEntryValues { count: 2, extra: 0 },
        owner: None,
        condition: Some(0.5),
    });

    world
        .set_item(item_form, item(ItemKind::Miscellaneous, 15))
        .expect("item");
    world
        .set_item(container_form, container)
        .expect("container");

    assert_eq!(
        world.item_by_form(id(0x800)).map(|item| item.value),
        Some(15)
    );

    let stored = world.item_by_form(id(0x801)).expect("container");
    assert_eq!(stored.kind, ItemKind::Container);
    assert_eq!(stored.contained_items[0].count, 2);
    assert_eq!(stored.contained_items[0].condition, Some(0.5));
}

#[test]
fn rejects_item_components_on_other_record_kinds() {
    let mut world = World::new();
    let static_form = add(&mut world, 0x800, RecordKind::Static);

    assert!(matches!(
        world.set_item(static_form, item(ItemKind::Miscellaneous, 1)),
        Err(WorldError::WrongKind {
            expected: RecordKind::Item,
            ..
        })
    ));
}

#[test]
fn stores_resolved_form_lists() {
    let mut world = World::new();
    let list_form = add(&mut world, 0x810, RecordKind::FormList);
    let list = FormList {
        editor_id: Some("TestList".to_string()),
        forms: vec![FormId::from_raw(0x800), FormId::from_raw(0x801)],
    };

    world.set_form_list(list_form, list.clone()).expect("list");

    assert_eq!(world.form_list_data(list_form), Some(&list));
    assert_eq!(world.form_list_by_form(id(0x810)), Some(&list));
}

fn assert_leveled_item_store(world: &mut World) {
    let list_form = add(world, 0x820, RecordKind::LeveledItem);
    let list = LeveledItem {
        editor_id: Some("TestLeveled".to_string()),
        chance_none: 10,
        flags: 0x05,
        chance_global: None,
        entries: vec![LeveledItemEntry {
            item: id(0x800),
            values: openfnv_data::LeveledItemEntryValues {
                level: 2,
                count: 3,
                extra: 0,
            },
            owner: None,
            condition: Some(0.75),
        }],
    };
    world
        .set_leveled_item(list_form, list.clone())
        .expect("leveled item");
    assert_eq!(world.leveled_item_by_form(id(0x820)), Some(&list));
}

fn assert_armor_addon_store(world: &mut World) {
    let addon_form = add(world, 0x821, RecordKind::ArmorAddon);
    let addon = ArmorAddon {
        editor_id: Some("TestAddon".to_string()),
        name: Some("Test Addon".to_string()),
    };
    world
        .set_armor_addon(addon_form, addon.clone())
        .expect("armor addon");
    assert_eq!(world.armor_addon_by_form(id(0x821)), Some(&addon));
}

fn assert_actor_base_store(world: &mut World) {
    let actor_form = add(world, 0x822, RecordKind::ActorBase);
    let actor = ActorBase {
        configuration: openfnv_data::ActorConfiguration {
            barter_gold: 250,
            calc_level_min: 1,
            level: 4,
            calc_level_max: 10,
            ..openfnv_data::ActorConfiguration::default()
        },
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("TestActor".to_string()),
            name: Some("Test Actor".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        ..ActorBase::default()
    };
    world
        .set_actor_base(actor_form, actor.clone())
        .expect("actor base");
    assert_eq!(world.actor_base_by_form(id(0x822)), Some(&actor));
}

#[test]
fn stores_leveled_lists_armor_addons_and_actor_bases() {
    let mut world = World::new();

    assert_leveled_item_store(&mut world);
    assert_armor_addon_store(&mut world);
    assert_actor_base_store(&mut world);
}

#[test]
fn resolves_script_attachments_on_items_statics_actors_and_references() {
    let (mut world, stat, _, cell) = world_with_cell();
    let script_form = add(&mut world, 0x810, RecordKind::Script);
    let script = Script {
        editor_id: Some("AttachedScript".to_string()),
        ..Script::default()
    };
    world.set_script(script_form, script).expect("script");
    world
        .set_static(
            stat,
            Static {
                editor_id: Some("ScriptedBase".to_string()),
                model: None,
                script: Some(id(0x810)),
            },
        )
        .expect("static");
    assert_eq!(world.script_attachment(id(0x800)), Some(id(0x810)));
    assert_eq!(
        world
            .script_by_form(id(0x810))
            .and_then(|script| script.editor_id.as_deref()),
        Some("AttachedScript")
    );

    attach_item_script(&mut world, 0x810);
    attach_actor_script(&mut world, 0x810);

    let reference_form = add(&mut world, 0x801, RecordKind::Reference);
    world
        .place_reference(reference_form, stat, cell, reference_value(id(0x800)))
        .expect("reference");
    assert_eq!(world.reference_script(id(0x801)), Some(id(0x810)));
}

fn attach_item_script(world: &mut World, script: u32) {
    let item_form = add(world, 0x811, RecordKind::Item);
    world
        .set_item(
            item_form,
            Item {
                kind: ItemKind::Miscellaneous,
                script: Some(id(script)),
                ..Item::default()
            },
        )
        .expect("item");
    assert_eq!(world.script_attachment(id(0x811)), Some(id(script)));
}

fn attach_actor_script(world: &mut World, script: u32) {
    let actor_form = add(world, 0x812, RecordKind::ActorBase);
    world
        .set_actor_base(
            actor_form,
            ActorBase {
                attachments: openfnv_data::ActorAttachments {
                    script: Some(id(script)),
                    ..openfnv_data::ActorAttachments::default()
                },
                ..ActorBase::default()
            },
        )
        .expect("actor base");
    assert_eq!(world.script_attachment(id(0x812)), Some(id(script)));
}

#[test]
fn stores_actor_base_and_faction_components() {
    use openfnv_data::{ActorValue, Faction, FactionRank, FactionReaction, FactionRelation};

    let (mut world, _) = actor_world();
    let stored = world.actor_base_by_form(id(0x840)).expect("actor");
    let actor = stored.clone();
    assert_eq!(stored, &actor);
    assert_eq!(actor.base_actor_value(ActorValue::Guns), 35.0);
    assert_eq!(actor.faction_rank(id(0x841)), Some(2));
    assert!(world.set_actor_base_essential(id(0x840), true));
    assert!(
        world
            .actor_base_by_form(id(0x840))
            .expect("actor")
            .is_essential()
    );
    assert!(!world.set_actor_base_essential(id(0x842), true));

    let faction_form = add(&mut world, 0x841, RecordKind::Faction);
    let faction = Faction {
        editor_id: Some("Faction".to_string()),
        flags: 0x02,
        relations: vec![FactionRelation {
            faction: id(0x840),
            standing: openfnv_data::FactionRelationModifier { modifier: 3 },
            fight_reaction: FactionReaction::Friend,
        }],
        ranks: vec![FactionRank::default()],
        ..Faction::default()
    };
    world
        .set_faction(faction_form, faction.clone())
        .expect("faction");
    assert_eq!(world.faction_by_form(id(0x841)), Some(&faction));
    assert!(world.is_faction(id(0x841)));
    assert_eq!(
        world
            .faction_record_relation(id(0x841), id(0x840))
            .map(|relation| relation.modifier),
        Some(3)
    );
}

#[test]
fn stores_race_class_perk_and_voice_components() {
    use openfnv_data::{ActorValue, Class, Perk, Race, VoiceType};

    let (mut world, _, _, _) = world_with_cell();
    let race_form = add(&mut world, 0x842, RecordKind::Race);
    let race = Race {
        editor_id: Some("Race".to_string()),
        flags: 0x01,
        ..Race::default()
    };
    world.set_race(race_form, race.clone()).expect("race");
    assert_eq!(world.race_by_form(id(0x842)), Some(&race));
    assert!(world.is_race(id(0x842)));

    let class_form = add(&mut world, 0x843, RecordKind::Class);
    let class = Class {
        editor_id: Some("Class".to_string()),
        tag_skills: vec![ActorValue::Guns],
        ..Class::default()
    };
    world.set_class(class_form, class.clone()).expect("class");
    assert_eq!(world.class_by_form(id(0x843)), Some(&class));
    assert!(world.is_class(id(0x843)));

    let perk_form = add(&mut world, 0x845, RecordKind::Perk);
    let perk = Perk {
        editor_id: Some("Perk".to_string()),
        ranks: 2,
        ..Perk::default()
    };
    world.set_perk(perk_form, perk.clone()).expect("perk");
    assert_eq!(world.perk_by_form(id(0x845)), Some(&perk));

    let voice_form = add(&mut world, 0x844, RecordKind::VoiceType);
    let voice = VoiceType {
        editor_id: Some("Voice".to_string()),
        is_female: true,
        ..VoiceType::default()
    };
    world.set_voice_type(voice_form, voice).expect("voice type");
    assert!(world.voice_type_by_form(id(0x844)).is_some());
}

fn assert_actor_reference_types(
    world: &mut World,
    cell: crate::CellHandle,
    base_handle: crate::FormHandle,
) {
    for (raw, kind, type_id, signature) in [
        (0x847, RecordKind::ActorReference, 59, "ACHR"),
        (0x848, RecordKind::CreatureReference, 60, "ACRE"),
    ] {
        let reference_form = add(world, raw, kind);
        world
            .place_reference(
                reference_form,
                base_handle,
                cell,
                reference_value(id(0x840)),
            )
            .expect("actor reference");
        assert_eq!(world.form_type_id(id(raw)), Some(type_id));
        assert_eq!(world.form_type_signature(id(raw)), Some(signature));
        assert!(world.has_reference(id(raw)));
    }
}

#[test]
fn resolves_reference_actor_queries_and_form_type_ids() {
    let (mut world, cell) = actor_world();
    add(&mut world, 0x841, RecordKind::Faction);
    add(&mut world, 0x842, RecordKind::Race);
    add(&mut world, 0x843, RecordKind::Class);
    add(&mut world, 0x844, RecordKind::VoiceType);
    add(&mut world, 0x845, RecordKind::Perk);

    let reference_form = add(&mut world, 0x846, RecordKind::Reference);
    let base_handle = world.form(id(0x840)).expect("base handle");
    world
        .place_reference(
            reference_form,
            base_handle,
            cell,
            reference_value(id(0x840)),
        )
        .expect("reference");
    assert_eq!(world.reference_actor_base(id(0x846)), Some(id(0x840)));
    assert!(world.reference_is_actor(id(0x846)));
    assert_eq!(
        world
            .reference_actor(id(0x846))
            .map(|actor| actor.identity.editor_id.as_deref()),
        Some(Some("ActorBase"))
    );
    assert_eq!(world.form_type_id(id(0x841)), Some(8));
    assert_eq!(world.form_type_signature(id(0x841)), Some("FACT"));
    assert_eq!(world.form_type_signature(id(0x842)), Some("RACE"));
    assert_eq!(world.form_type_signature(id(0x843)), Some("CLAS"));
    assert_eq!(world.form_type_signature(id(0x845)), Some("PERK"));
    assert_eq!(world.form_type_signature(id(0x844)), Some("VTYP"));
    assert_actor_reference_types(&mut world, cell, base_handle);
}

fn actor_world() -> (World, crate::CellHandle) {
    let (mut world, _, _, cell) = world_with_cell();
    let base_form = add(&mut world, 0x840, RecordKind::ActorBase);
    let actor = actor_base(id(0x841), id(0x842), id(0x843), id(0x844));

    world.set_actor_base(base_form, actor).expect("actor base");

    (world, cell)
}

fn actor_base(faction: FormId, race: FormId, class: FormId, voice: FormId) -> ActorBase {
    use openfnv_data::{ActorAttributes, ActorFaction, ActorSkill, ActorValue};

    ActorBase {
        identity: openfnv_data::ActorIdentity {
            editor_id: Some("ActorBase".to_string()),
            ..openfnv_data::ActorIdentity::default()
        },
        configuration: openfnv_data::ActorConfiguration {
            base_health: 120,
            ..openfnv_data::ActorConfiguration::default()
        },
        attributes: ActorAttributes {
            luck: 7,
            ..ActorAttributes::default()
        },
        skills: vec![ActorSkill {
            skill: ActorValue::Guns,
            values: openfnv_data::ActorSkillValues {
                value: 30,
                offset: 5,
            },
        }],
        factions: vec![ActorFaction {
            faction,
            membership: openfnv_data::ActorFactionRank { rank: 2 },
        }],
        relations: openfnv_data::ActorRelations {
            race: Some(race),
            class: Some(class),
            voice_type: Some(voice),
            ..openfnv_data::ActorRelations::default()
        },
        ..ActorBase::default()
    }
}
