//! Ownership and actor forms seeded into the world command fixture.

use openfnv_core::Position;
use openfnv_data::{ActorBase, ActorFaction, Cell as CellData, Faction, RecordKind, Rotation};
use openfnv_world::World;

use super::{ACTOR_BASE, ACTOR_REF, FACTION, OWNED_CELL, PLAYER_BASE, add, place, reference};

/// Adds actor bases, a faction, an owned cell and an actor reference.
pub(super) fn seed_ownership(world: &mut World) {
    seed_actor_bases(world);
    seed_owned_cell(world);
}

fn seed_actor_bases(world: &mut World) {
    add(world, PLAYER_BASE, RecordKind::ActorBase, 0);

    let player_base = world.form(PLAYER_BASE).expect("player base");

    world
        .set_actor_base(player_base, ActorBase::default())
        .expect("player base data");

    add(world, FACTION, RecordKind::Faction, 0);

    let faction = world.form(FACTION).expect("faction");

    world
        .set_faction(faction, Faction::default())
        .expect("faction data");

    add(world, ACTOR_BASE, RecordKind::ActorBase, 0);

    let actor_base = world.form(ACTOR_BASE).expect("actor base");

    world
        .set_actor_base(
            actor_base,
            ActorBase {
                factions: vec![ActorFaction {
                    faction: FACTION,
                    membership: openfnv_data::ActorFactionRank { rank: 1 },
                }],
                ..ActorBase::default()
            },
        )
        .expect("actor base data");
}

fn seed_owned_cell(world: &mut World) {
    add(world, OWNED_CELL, RecordKind::Cell, 0);

    let owned_cell = world.form(OWNED_CELL).expect("owned cell");

    world
        .add_cell(
            owned_cell,
            CellData {
                ownership: openfnv_data::CellOwnership {
                    owner: Some(FACTION),
                    faction_rank: 1,
                },
                ..CellData::default()
            },
            None,
        )
        .expect("owned cell data");

    add(world, ACTOR_REF, RecordKind::Reference, 0);

    place(
        world,
        ACTOR_REF,
        OWNED_CELL,
        reference(ACTOR_BASE, Position::ZERO, Rotation::ZERO, |_| {}),
    );
}
