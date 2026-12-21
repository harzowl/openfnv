//! Dialogue condition function evaluation and comparison operators.

use openfnv_core::FormId;
use openfnv_data::DialogueCondition;

use super::{HostAdapter, PLAYER_REFERENCE};

/// Evaluates one condition function against the current host state.
pub(super) fn condition_value(
    host: &HostAdapter<'_>,
    condition: &DialogueCondition,
    subject: Option<FormId>,
) -> Option<f64> {
    match condition.function {
        0x0048 => identity_value(host, condition, subject),
        0x0046 => sex_value(host, condition, subject),
        0x003a => quest_stage_value(host, condition),
        0x003b => stage_done_value(host, condition),
        0x004f => quest_variable_value(host, condition),
        0x01a2..=0x01a5 => objective_value(host, condition),
        _ => None,
    }
}

/// Evaluates `GetIsID` against the subject base form.
fn identity_value(
    host: &HostAdapter<'_>,
    condition: &DialogueCondition,
    subject: Option<FormId>,
) -> Option<f64> {
    let subject = subject?;
    let base = if subject == PLAYER_REFERENCE {
        FormId::from_raw(0x0000_0007)
    } else {
        host.world.reference_base(subject)?
    };
    let expected = FormId::from_raw(condition.first_arg);

    Some(f64::from(base == expected))
}

/// Evaluates `GetIsSex` from the player profile or actor base data.
fn sex_value(
    host: &HostAdapter<'_>,
    condition: &DialogueCondition,
    subject: Option<FormId>,
) -> Option<f64> {
    let subject = subject?;
    let female = if subject == PLAYER_REFERENCE {
        !host.shared.presentation.player.sex_male
    } else {
        host.shared
            .actor_state
            .actors
            .get(&subject)
            .and_then(|actor| actor.sex_override)
            .unwrap_or_else(|| {
                host.world
                    .actor_base_by_form(host.world.reference_base(subject).unwrap_or(subject))
                    .is_some_and(|base| base.is_female())
            })
    };

    Some(f64::from(female == (condition.first_arg != 0)))
}

/// Evaluates `GetStage` for the quest encoded in the first argument.
fn quest_stage_value(host: &HostAdapter<'_>, condition: &DialogueCondition) -> Option<f64> {
    let quest = FormId::from_raw(condition.first_arg);
    let stage = host
        .shared
        .quest_state
        .quests
        .get(&quest)
        .map_or(0, |state| state.stage);

    Some(f64::from(stage))
}

/// Evaluates `GetStageDone` for the quest and stage arguments.
fn stage_done_value(host: &HostAdapter<'_>, condition: &DialogueCondition) -> Option<f64> {
    let quest = FormId::from_raw(condition.first_arg);
    let stage = condition.second_arg as u16;
    let done = host
        .shared
        .quest_state
        .quests
        .get(&quest)
        .is_some_and(|state| state.stages_done.contains(&stage));

    Some(f64::from(done))
}

/// Evaluates `GetQuestVariable` for the quest local variable ID.
fn quest_variable_value(host: &HostAdapter<'_>, condition: &DialogueCondition) -> Option<f64> {
    let quest = FormId::from_raw(condition.first_arg);

    Some(
        host.shared
            .global_vars
            .quest_locals
            .get(&quest)
            .map_or(0.0, |locals| locals.get(condition.second_arg)),
    )
}

/// Evaluates objective displayed/completed condition functions.
fn objective_value(host: &HostAdapter<'_>, condition: &DialogueCondition) -> Option<f64> {
    let quest = FormId::from_raw(condition.first_arg);
    let objective_id = condition.second_arg as u16;
    let objective = host
        .shared
        .quest_state
        .quests
        .get(&quest)
        .and_then(|state| state.objectives.get(&objective_id))?;
    let value = match condition.function {
        0x01a2 | 0x01a4 => objective.completed,
        0x01a3 | 0x01a5 => objective.displayed,
        _ => false,
    };

    Some(f64::from(value))
}

/// Applies one Fallout condition comparison code to two values.
pub(super) fn compare_condition(code: u8, left: f64, right: f64) -> bool {
    match code {
        0 => (left - right).abs() < f64::EPSILON,
        1 => (left - right).abs() >= f64::EPSILON,
        2 => left > right,
        3 => left >= right,
        4 => left < right,
        5 => left <= right,
        _ => true,
    }
}
