//! Console faction membership and inter-faction reaction handlers.

use super::*;

handler!(get_in_faction, "GetInFaction", |invocation, context| {
    let (owner, faction) = required!(owner_form(&context, &invocation));

    query_flag(&mut context, "GetInFaction", |host| {
        host.faction_rank(owner, faction).map(|rank| rank >= 0)
    })
});

handler!(get_faction_rank, "GetFactionRank", |invocation, context| {
    let (owner, faction) = required!(owner_form(&context, &invocation));

    query_integer(&mut context, "GetFactionRank", |host| {
        host.faction_rank(owner, faction)
    })
});

handler!(
    get_faction_rank_difference,
    "GetFactionRankDifference",
    |invocation, context| {
        let (faction, target) = required!(form_pair(&context, &invocation));
        let owner = owner_or_player(&invocation);

        query_integer(&mut context, "GetFactionRankDifference", |host| {
            let owner_rank = host.faction_rank(owner, faction)?;
            let target_rank = host.faction_rank(target, faction)?;

            Ok(owner_rank - target_rank)
        })
    }
);

handler!(set_faction_rank, "SetFactionRank", |invocation, context| {
    let (owner, faction, rank) = required!(owned_form_number(&context, &invocation, 1));

    run_unit(&mut context, |host| {
        host.set_faction_rank(owner, faction, rank as i32)
    })
});

handler!(mod_faction_rank, "ModFactionRank", |invocation, context| {
    let (owner, faction, delta) = required!(owned_form_number(&context, &invocation, 1));

    run_unit(&mut context, |host| {
        host.mod_faction_rank(owner, faction, delta as i32)
    })
});

handler!(add_to_faction, "AddToFaction", |invocation, context| {
    let args = required!(owned_form_number(&context, &invocation, 1));

    run_unit(&mut context, |host| {
        host.add_to_faction(args.0, args.1, args.2 as i32)
    })
});

handler!(
    remove_from_faction,
    "RemoveFromFaction",
    |invocation, context| {
        let (owner, faction) = required!(owned_form(&context, &invocation));

        run_unit(&mut context, |host| {
            host.remove_from_faction(owner, faction)
        })
    }
);

handler!(
    remove_from_all_factions,
    "RemoveFromAllFactions",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        run_unit(&mut context, |host| host.remove_from_all_factions(owner))
    }
);

handler!(
    get_faction_reaction,
    "GetFactionReaction",
    |invocation, context| {
        let (faction, target) = required!(form_pair(&context, &invocation));

        query_integer(&mut context, "GetFactionReaction", |host| {
            host.faction_reaction(faction, target)
        })
    }
);

handler!(
    set_faction_reaction,
    "SetFactionReaction",
    |invocation, context| {
        let (faction, target, value) = required!(form_pair_number(&context, &invocation, 2));

        run_unit(&mut context, |host| {
            host.set_faction_reaction(faction, target, value as i32)
        })
    }
);

handler!(
    mod_faction_reaction,
    "ModFactionReaction",
    |invocation, context| {
        let (faction, target, delta) = required!(form_pair_number(&context, &invocation, 2));

        run_unit(&mut context, |host| {
            host.mod_faction_reaction(faction, target, delta as i32)
        })
    }
);

handler!(
    get_faction_relation,
    "GetFactionRelation",
    |invocation, context| {
        let (owner, target) = required!(owner_form(&context, &invocation));

        query_integer(&mut context, "GetFactionRelation", |host| {
            host.faction_relation(owner, target)
        })
    }
);

handler!(set_enemy, "SetEnemy", |invocation, context| {
    let args = required!(form_pair_flags(&context, &invocation));

    run_unit(&mut context, |host| {
        host.set_factions_enemy(args.0, args.1, args.2, args.3)
    })
});

handler!(set_ally, "SetAlly", |invocation, context| {
    let args = required!(form_pair_flags(&context, &invocation));

    run_unit(&mut context, |host| {
        host.set_factions_ally(args.0, args.1, args.2, args.3)
    })
});

handler!(
    get_pc_in_faction,
    "GetPCInFaction",
    |invocation, context| {
        let (_, faction) = required!(owner_form(&context, &invocation));

        query_flag(&mut context, "GetPCInFaction", |host| {
            host.pc_in_faction(faction)
        })
    }
);

handler!(same_faction, "SameFaction", |invocation, context| {
    let (owner, target) = required!(owner_form(&context, &invocation));

    query_flag(&mut context, "SameFaction", |host| {
        host.same_faction(owner, target)
    })
});

handler!(
    same_faction_as_pc,
    "SameFactionAsPC",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        query_flag(&mut context, "SameFactionAsPC", |host| {
            host.same_faction(owner, PLAYER_REFERENCE)
        })
    }
);
