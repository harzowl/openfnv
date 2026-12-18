//! Console actor-value, health and level handlers.

use super::*;

handler!(get_actor_value, "GetActorValue", |invocation, context| {
    query_actor_value(&mut context, &invocation, |host, target, value| {
        host.actor_value(target, value)
    })
});

handler!(
    get_base_actor_value,
    "GetBaseActorValue",
    |invocation, context| {
        query_actor_value(&mut context, &invocation, |host, target, value| {
            host.base_actor_value(target, value)
        })
    }
);

handler!(
    get_permanent_actor_value,
    "GetPermanentActorValue",
    |invocation, context| {
        query_actor_value(&mut context, &invocation, |host, target, value| {
            host.permanent_actor_value(target, value)
        })
    }
);

handler!(set_actor_value, "SetActorValue", |invocation, context| {
    let (value, amount) = required!(actor_value_amount(&invocation));

    if value == ActorValue::SpeedMult && amount <= 0.0 {
        return CommandResult::error("Invalid numeric value.");
    }

    let target = required!(owner_arg(&invocation));

    run_unit(&mut context, |host| {
        host.set_actor_value(target, value, amount as f32)
    })
});

handler!(mod_actor_value, "ModActorValue", |invocation, context| {
    value_edit(&mut context, &invocation, |host, target, value, amount| {
        host.mod_actor_value(target, value, amount)
    })
});

handler!(
    force_actor_value,
    "ForceActorValue",
    |invocation, context| {
        value_edit(&mut context, &invocation, |host, target, value, amount| {
            host.force_actor_value(target, value, amount)
        })
    }
);

handler!(
    damage_actor_value,
    "DamageActorValue",
    |invocation, context| {
        value_edit(&mut context, &invocation, |host, target, value, amount| {
            host.damage_actor_value(target, value, amount)
        })
    }
);

handler!(
    restore_actor_value,
    "RestoreActorValue",
    |invocation, context| {
        value_edit(&mut context, &invocation, |host, target, value, amount| {
            host.restore_actor_value(target, value, amount)
        })
    }
);

handler!(
    get_health_percentage,
    "GetHealthPercentage",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        run_host(&mut context, |host| host.health_percentage(target)).map_or_else(
            |result| result,
            |value| percentage_result("HealthPercentage", value),
        )
    }
);

handler!(
    get_fatigue_percentage,
    "GetFatiguePercentage",
    |invocation, context| {
        let target = owner_or_player(&invocation);

        run_host(&mut context, |host| host.fatigue_percentage(target)).map_or_else(
            |result| result,
            |value| percentage_result("FatiguePercentage", value),
        )
    }
);

handler!(reset_health, "ResetHealth", |invocation, context| {
    let target = required!(owner_arg(&invocation));

    run_unit(&mut context, |host| host.reset_health(target))
});

handler!(get_level, "GetLevel", |invocation, context| {
    let target = owner_or_player(&invocation);
    let level = run_host(&mut context, |host| host.actor_level(target));

    match level {
        Ok(value) => CommandResult::ok(integer_line("level", i64::from(value))),
        Err(result) => result,
    }
});

handler!(set_level, "SetLevel", |invocation, context| {
    let level = required!(number_arg(&invocation, 0));
    let target = required!(owner_arg(&invocation));
    let use_calc = invocation.number(1).is_some_and(|value| value != 0.0);
    let minimum = bounded_level_argument(&invocation, 2);
    let maximum = bounded_level_argument(&invocation, 3);

    run_unit(&mut context, |host| {
        host.set_actor_level(target, level as i32, use_calc, minimum, maximum)
    })
});

handler!(
    get_actor_value_info,
    "GetActorValueInfo",
    |invocation, context| {
        let value = required!(required_actor_value(&invocation));
        let target = owner_or_player(&invocation);
        match actor_value_details(&mut context, target, value) {
            Ok(lines) => CommandResult::ok(lines),
            Err(result) => result,
        }
    }
);

handler!(mod_pc_skill, "ModPCSkill", |invocation, context| {
    pc_value_edit(&mut context, &invocation, ActorValue::is_skill, |amount| {
        amount as f32
    })
});

handler!(mod_pc_attribute, "ModPCAttribute", |invocation, context| {
    pc_value_edit(
        &mut context,
        &invocation,
        ActorValue::is_attribute,
        |amount| amount as f32,
    )
});

handler!(advance_pc_skill, "AdvancePCSkill", |invocation, context| {
    pc_value_edit(&mut context, &invocation, ActorValue::is_skill, |amount| {
        f32::from(amount as i16)
    })
});

/// Applies a filtered player skill or attribute edit from invocation arguments.
fn pc_value_edit(
    context: &mut ConsoleContext<'_>,
    invocation: &Invocation,
    accepts: impl FnOnce(ActorValue) -> bool,
    scale: impl FnOnce(i32) -> f32,
) -> CommandResult {
    let value = required!(required_actor_value(invocation));
    let amount = required!(number_arg(invocation, 1)) as i32;

    if !accepts(value) {
        return done();
    }

    let delta = scale(amount);

    run_unit(context, |host| {
        host.mod_actor_value(PLAYER_REFERENCE, value, delta)
    })
}

/// Parses the value and target then runs one actor value query.
fn query_actor_value(
    context: &mut ConsoleContext<'_>,
    invocation: &Invocation,
    run: impl FnOnce(
        &mut dyn openfnv_obscript::ActorHost,
        FormId,
        ActorValue,
    ) -> Result<f32, openfnv_obscript::ScriptError>,
) -> CommandResult {
    let value = match required_actor_value(invocation) {
        Ok(value) => value,
        Err(result) => return result,
    };
    let target = owner_or_player(invocation);
    let output = run_host(context, |host| run(host, target, value));

    format_value_result(output, value)
}

/// Formats a floating-point value result with an explicit label.
fn percentage_result(label: &str, value: f32) -> CommandResult {
    CommandResult::ok(float_line(label, f64::from(value)))
}

/// Formats one actor value query result or returns its failure.
fn format_value_result(output: Result<f32, CommandResult>, value: ActorValue) -> CommandResult {
    match output {
        Ok(result) => CommandResult::ok(float_line(value.label(), f64::from(result))),
        Err(result) => result,
    }
}

/// Parses value-edit arguments and runs one host edit closure.
fn value_edit(
    context: &mut ConsoleContext<'_>,
    invocation: &Invocation,
    run: impl FnOnce(
        &mut dyn openfnv_obscript::ActorHost,
        FormId,
        ActorValue,
        f32,
    ) -> Result<(), openfnv_obscript::ScriptError>,
) -> CommandResult {
    let (value, amount) = match actor_value_amount(invocation) {
        Ok(args) => args,
        Err(result) => return result,
    };
    let target = match owner_arg(invocation) {
        Ok(target) => target,
        Err(result) => return result,
    };

    run_unit(context, |host| run(host, target, value, amount as f32))
}

/// Reads one bounded non-negative level argument.
fn bounded_level_argument(invocation: &Invocation, index: usize) -> Option<i32> {
    invocation
        .number(index)
        .filter(|value| *value >= 0.0)
        .map(|value| value as i32)
}

/// Collects the formatted value layers printed by `GetActorValueInfo`.
fn actor_value_details(
    context: &mut ConsoleContext<'_>,
    target: FormId,
    value: ActorValue,
) -> Result<Vec<String>, CommandResult> {
    let current = run_host(context, |host| host.actor_value(target, value));
    let permanent = run_host(context, |host| host.permanent_actor_value(target, value));
    let base = run_host(context, |host| host.base_actor_value(target, value));
    let (Ok(current), Ok(permanent), Ok(base)) = (current, permanent, base) else {
        return Err(CommandResult::error("Unknown reference."));
    };

    Ok(vec![
        format!("{} on {:08X}", value.label(), target.raw()),
        format!("Current Value: {current:.2}"),
        format!("Computed Base: {base:.2}"),
        format!("Permanent: {permanent:.2}"),
        format!("Damage: {:.2}", (permanent - current).max(0.0)),
    ])
}
