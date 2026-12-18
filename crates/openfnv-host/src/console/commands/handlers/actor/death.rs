//! Console essential, death, killer and god-mode handlers.

use super::*;

handler!(is_essential, "IsEssential", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "IsEssential", |host| {
        host.is_essential(target)
    })
});

handler!(set_essential, "SetEssential", |invocation, context| {
    let base = required!(form_arg(&context, &invocation, 0));
    let flag = invocation.number(1).unwrap_or(1.0) != 0.0;

    run_unit(&mut context, |host| {
        host.set_actor_base_essential(base, flag)
    })
});

handler!(
    is_actor_ref_essential,
    "IsActorRefEssential",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        query_flag(&mut context, "IsActorRefEssential", |host| {
            host.is_actor_ref_essential(target)
        })
    }
);

handler!(
    set_actor_ref_essential,
    "SetActorRefEssential",
    |invocation, context| {
        let flag = required!(number_arg(&invocation, 0));
        let target = owner_or_player(&invocation);

        run_unit(&mut context, |host| {
            host.set_actor_ref_essential(target, flag != 0.0)
        })
    }
);

handler!(get_dead, "GetDead", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_flag(&mut context, "GetDead", |host| host.is_dead(target))
});

handler!(get_dead_count, "GetDeadCount", |invocation, context| {
    let base = required!(form_arg(&context, &invocation, 0));

    query_integer(&mut context, "GetDeadCount", |host| host.dead_count(base))
});

handler!(kill_actor, "KillActor", |invocation, context| {
    let owner = required!(owner_arg(&invocation));
    let killer = required!(optional_reference(&context, &invocation));

    run_unit(&mut context, |host| host.kill_actor(owner, killer))
});

handler!(resurrect_actor, "ResurrectActor", |invocation, context| {
    let owner = required!(owner_arg(&invocation));

    run_unit(&mut context, |host| host.resurrect_actor(owner))
});

handler!(get_time_dead, "GetTimeDead", |invocation, context| {
    let target = owner_or_player(&invocation);

    query_float(&mut context, "GetTimeDead", |host| host.time_dead(target))
});

handler!(is_killer, "IsKiller", |invocation, context| {
    let target = owner_or_player(&invocation);
    let killer = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "IsKiller", |host| {
        host.is_killer(target, killer)
    })
});

handler!(is_killer_object, "IsKillerObject", |invocation, context| {
    let target = owner_or_player(&invocation);
    let list = required!(form_arg(&context, &invocation, 0));

    query_flag(&mut context, "IsKillerObject", |host| {
        host.killer_in_list(target, list)
    })
});

handler!(kill_all_actors, "KillAllActors", |invocation, context| {
    let killer = required!(optional_reference(&context, &invocation));

    run_unit(&mut context, |host| host.kill_all_actors(killer))
});

handler!(
    get_cause_of_death,
    "GetCauseofDeath",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        query_integer(&mut context, "GetCauseofDeath", |host| {
            host.cause_of_death(target)
        })
    }
);

handler!(toggle_god_mode, "ToggleGodMode", |_invocation, context| {
    toggle_mode(&mut context, "God")
});

handler!(
    toggle_demigod_mode,
    "ToggleDemigodMode",
    |_invocation, context| { toggle_mode(&mut context, "Demigod") }
);

/// Resolves an optional reference argument at index zero.
fn optional_reference(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<Option<FormId>, CommandResult> {
    let Some(query) = invocation.text(0) else {
        return Ok(None);
    };
    let Some(session) = context.host.session.as_ref() else {
        return Err(CommandResult::done());
    };

    resolve_reference(session, query)
        .map(Some)
        .ok_or_else(|| CommandResult::error(format!("Unknown reference: {query}")))
}

/// Toggles invulnerability and reports the named mode transition.
fn toggle_mode(context: &mut ConsoleContext<'_>, name: &str) -> CommandResult {
    match run_host(context, |host| host.toggle_invulnerable()) {
        Ok(enabled) => {
            let state = if enabled { "enabled" } else { "disabled" };

            CommandResult::ok(vec![format!("{name} mode {state}.")])
        }
        Err(result) => result,
    }
}
