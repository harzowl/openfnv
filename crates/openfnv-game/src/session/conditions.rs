//! Shared AND/OR grouping for dialogue and package conditions.

use openfnv_core::FormId;
use openfnv_data::DialogueCondition;
use openfnv_obscript::{ScriptRuntime, ScriptView};
use openfnv_world::World;

/// Evaluates a condition list with AND defaults and OR-combined branches.
pub(crate) fn evaluate_conditions(
    script: &mut ScriptRuntime,
    world: &mut World,
    view: &ScriptView,
    conditions: &[DialogueCondition],
    speaker: FormId,
    target: FormId,
) -> bool {
    let mut passed = true;
    let mut in_or = false;
    let mut or_value = false;

    for condition in conditions {
        let value = script.condition_passes(world, view, condition, Some(speaker), Some(target));

        if !in_or {
            if condition.is_or() {
                in_or = true;
                or_value = value;
            } else {
                passed &= value;
            }
        } else {
            or_value |= value;

            if !condition.is_or() {
                passed &= or_value;
                in_or = false;
            }
        }
    }

    if in_or {
        passed &= or_value;
    }

    passed
}
