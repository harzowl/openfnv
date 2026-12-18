//! Console disposition, perk and actor-flag handlers.

use super::*;

handler!(get_disposition, "GetDisposition", |invocation, context| {
    let (owner, target) = required!(owner_form(&context, &invocation));

    query_integer(&mut context, "GetDisposition", |host| {
        host.disposition(owner, target)
    })
});

handler!(set_disposition, "SetDisposition", |invocation, context| {
    let (owner, target) = required!(owner_form(&context, &invocation));
    let value = required!(number_arg(&invocation, 1));

    query_integer(&mut context, "SetDisposition", |host| {
        host.set_disposition(owner, target, value as i32)
    })
});

handler!(mod_disposition, "ModDisposition", |invocation, context| {
    let (owner, target) = required!(owner_form(&context, &invocation));
    let delta = required!(number_arg(&invocation, 1));

    query_integer(&mut context, "ModDisposition", |host| {
        host.mod_disposition(owner, target, delta as i32)
    })
});

handler!(
    has_friend_disposition,
    "HasFriendDisposition",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        query_flag(&mut context, "HasFriendDisposition", |host| {
            host.has_friend_disposition(owner)
        })
    }
);

handler!(
    friend_disposition_boost,
    "FriendDispositionBoost",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        run_unit(&mut context, |host| host.friend_disposition_boost(owner))
    }
);

handler!(add_perk, "AddPerk", |invocation, context| {
    let (owner, perk) = required!(owner_form(&context, &invocation));

    query_integer(&mut context, "AddPerk", |host| {
        host.add_perk(owner, perk).map(i32::from)
    })
});

handler!(remove_perk, "RemovePerk", |invocation, context| {
    let (owner, perk) = required!(owner_form(&context, &invocation));

    run_unit(&mut context, |host| host.remove_perk(owner, perk))
});

handler!(has_perk, "HasPerk", |invocation, context| {
    let (owner, perk) = required!(owner_form(&context, &invocation));

    query_flag(&mut context, "HasPerk", |host| {
        host.perk_rank(owner, perk).map(|rank| rank > 0)
    })
});

handler!(
    set_ignore_friendly_hits,
    "SetIgnoreFriendlyHits",
    |invocation, context| {
        let (owner, flag) = owner_flag(&invocation);

        run_unit(&mut context, |host| {
            host.set_ignore_friendly_hits(owner, flag)
        })
    }
);

handler!(
    get_ignore_friendly_hits,
    "GetIgnoreFriendlyHits",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        query_flag(&mut context, "GetIgnoreFriendlyHits", |host| {
            host.ignore_friendly_hits(owner)
        })
    }
);

handler!(get_friend_hit, "GetFriendHit", |invocation, context| {
    let owner = owner_or_player(&invocation);

    query_integer(&mut context, "GetFriendHit", |host| host.friend_hits(owner))
});

handler!(set_unconscious, "SetUnconscious", |invocation, context| {
    let (owner, flag) = owner_flag(&invocation);

    run_unit(&mut context, |host| host.set_unconscious(owner, flag))
});

handler!(get_unconscious, "GetUnconscious", |invocation, context| {
    let owner = owner_or_player(&invocation);

    query_flag(&mut context, "GetUnconscious", |host| {
        host.unconscious(owner)
    })
});

handler!(
    set_player_teammate,
    "SetPlayerTeammate",
    |invocation, context| {
        let (owner, flag) = owner_flag(&invocation);

        run_unit(&mut context, |host| host.set_teammate(owner, flag))
    }
);

handler!(
    get_player_teammate,
    "GetPlayerTeammate",
    |invocation, context| {
        let owner = owner_or_player(&invocation);

        query_flag(&mut context, "GetPlayerTeammate", |host| {
            host.teammate(owner)
        })
    }
);

handler!(
    get_player_teammate_count,
    "GetPlayerTeammateCount",
    |_invocation, context| {
        query_integer(&mut context, "GetPlayerTeammateCount", |host| {
            host.teammate_count()
        })
    }
);
