//! Console faction crime totals and player faction flag handlers.

use super::*;

handler!(
    get_minor_crime_count,
    "GetMinorCrimeCount",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        query_integer(&mut context, "GetMinorCrimeCount", |host| {
            host.minor_crime_count(target)
        })
    }
);

handler!(
    get_major_crime_count,
    "GetMajorCrimeCount",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        query_integer(&mut context, "GetMajorCrimeCount", |host| {
            host.major_crime_count(target)
        })
    }
);

handler!(ignore_crime, "IgnoreCrime", |invocation, context| {
    let target = owner_or_player(&invocation);
    let flag = required!(number_arg(&invocation, 0));

    run_unit(&mut context, |host| {
        host.set_ignore_crime(target, flag != 0.0)
    })
});

handler!(get_ignore_crime, "GetIgnoreCrime", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "GetIgnoreCrime", |host| {
        host.ignore_crime(target)
    })
});

handler!(get_pc_expelled, "GetPCExpelled", |invocation, context| {
    let (_, faction) = required!(owner_form(&context, &invocation));

    query_flag(&mut context, "GetPCExpelled", |host| {
        host.pc_expelled(faction)
    })
});

handler!(set_pc_expelled, "SetPCExpelled", |invocation, context| {
    let (faction, flag) = required!(faction_flag(&context, &invocation));

    run_unit(&mut context, |host| host.set_pc_expelled(faction, flag))
});

handler!(
    get_pc_faction_murder,
    "GetPCFactionMurder",
    |invocation, context| {
        let (_, faction) = required!(owner_form(&context, &invocation));

        query_flag(&mut context, "GetPCFactionMurder", |host| {
            host.pc_faction_murder(faction)
        })
    }
);

handler!(
    set_pc_faction_murder,
    "SetPCFactionMurder",
    |invocation, context| {
        let (faction, flag) = required!(faction_flag(&context, &invocation));

        run_unit(&mut context, |host| {
            host.set_pc_faction_murder(faction, flag)
        })
    }
);

handler!(
    get_pc_enemy_of_faction,
    "GetPCEnemyofFaction",
    |invocation, context| {
        let (_, faction) = required!(owner_form(&context, &invocation));

        query_flag(&mut context, "GetPCEnemyofFaction", |host| {
            host.pc_enemy_of_faction(faction)
        })
    }
);

handler!(
    set_pc_enemy_of_faction,
    "SetPCEnemyofFaction",
    |invocation, context| {
        let (faction, flag) = required!(faction_flag(&context, &invocation));

        run_unit(&mut context, |host| {
            host.set_pc_enemy_of_faction(faction, flag)
        })
    }
);

handler!(
    get_pc_faction_attack,
    "GetPCFactionAttack",
    |invocation, context| {
        let (_, faction) = required!(owner_form(&context, &invocation));

        query_flag(&mut context, "GetPCFactionAttack", |host| {
            host.pc_faction_attack(faction)
        })
    }
);

handler!(
    set_pc_faction_attack,
    "SetPCFactionAttack",
    |invocation, context| {
        let (faction, flag) = required!(faction_flag(&context, &invocation));

        run_unit(&mut context, |host| {
            host.set_pc_faction_attack(faction, flag)
        })
    }
);

handler!(
    clear_faction_player_enemy_flag,
    "ClearFactionPlayerEnemyFlag",
    |invocation, context| {
        let (_, faction) = required!(owner_form(&context, &invocation));

        run_unit(&mut context, |host| {
            host.set_pc_enemy_of_faction(faction, false)
        })
    }
);
