//! Console actor identity, race, class, sex and alignment handlers.

use super::*;

handler!(is_actor, "IsActor", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "IsActor", |host| host.is_actor(target))
});

handler!(get_is_creature, "GetIsCreature", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "GetIsCreature", |host| {
        host.is_creature(target)
    })
});

handler!(
    get_is_creature_type,
    "GetIsCreatureType",
    |invocation, context| {
        let target = owner_or_player(&invocation);
        let kind = required!(number_arg(&invocation, 0)) as i32;

        query_flag(&mut context, "GetIsCreatureType", |host| {
            host.is_creature_type(target, kind)
        })
    }
);

handler!(is_child, "IsChild", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "IsChild", |host| host.is_child(target))
});

handler!(
    get_is_playable_race,
    "GetIsPlayableRace",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        query_flag(&mut context, "GetIsPlayableRace", |host| {
            host.is_playable_race(target)
        })
    }
);

handler!(get_is_race, "GetIsRace", |invocation, context| {
    let target = owner_or_player(&invocation);
    let race = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "GetIsRace", |host| host.is_race(target, race))
});

handler!(get_is_class, "GetIsClass", |invocation, context| {
    let target = owner_or_player(&invocation);
    let class = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "GetIsClass", |host| {
        host.is_class(target, class)
    })
});

handler!(get_is_sex, "GetIsSex", |invocation, context| {
    let target = owner_or_player(&invocation);
    let sex = required!(integer_arg(&invocation, 0));

    query_flag(&mut context, "GetIsSex", |host| host.is_sex(target, sex))
});

handler!(
    get_is_voice_type,
    "GetIsVoiceType",
    |invocation, context| {
        let target = owner_or_player(&invocation);
        let voice = required!(form_arg(&context, &invocation, 0));

        query_flag(&mut context, "GetIsVoiceType", |host| {
            host.is_voice_type(target, voice)
        })
    }
);

handler!(same_race, "SameRace", |invocation, context| {
    let left = owner_or_player(&invocation);
    let right = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "SameRace", |host| host.same_race(left, right))
});

handler!(same_sex, "SameSex", |invocation, context| {
    let source = owner_or_player(&invocation);
    let target = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "SameSex", |host| {
        host.same_sex(source, target)
    })
});

handler!(same_race_as_pc, "SameRaceAsPC", |invocation, context| {
    let owner = owner_or_player(&invocation);

    query_flag(&mut context, "SameRaceAsPC", |host| {
        host.same_race(owner, PLAYER_REFERENCE)
    })
});

handler!(same_sex_as_pc, "SameSexAsPC", |invocation, context| {
    let owner = owner_or_player(&invocation);

    query_flag(&mut context, "SameSexAsPC", |host| {
        host.same_sex(owner, PLAYER_REFERENCE)
    })
});

handler!(get_pc_is_class, "GetPCIsClass", |invocation, context| {
    let class = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "GetPCIsClass", |host| host.pc_is_class(class))
});

handler!(get_pc_is_race, "GetPCIsRace", |invocation, context| {
    let race = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "GetPCIsRace", |host| host.pc_is_race(race))
});

handler!(get_pc_is_sex, "GetPCIsSex", |invocation, context| {
    let sex = required!(integer_arg(&invocation, 0));

    query_flag(&mut context, "GetPCIsSex", |host| host.pc_is_sex(sex))
});

handler!(get_is_alignment, "GetIsAlignment", |invocation, context| {
    let target = owner_or_player(&invocation);
    let alignment = required!(integer_arg(&invocation, 0));

    query_flag(&mut context, "GetIsAlignment", |host| {
        host.is_alignment(target, alignment)
    })
});

handler!(is_sneaking, "IsSneaking", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "IsSneaking", |host| host.is_sneaking(target))
});

handler!(is_actor_evil, "IsActorEvil", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "IsActorEvil", |host| {
        host.is_actor_evil(target)
    })
});
