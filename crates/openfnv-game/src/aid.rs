//! Aid-item effects and timed restoration.

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Condition, ConditionComparison, ConditionValue, IngestibleEffect, LoadOrder, Plugin, Record,
};
use serde::{Deserialize, Serialize};

use crate::cell::{PluginLoadOrder, resolve_record};
use crate::inventory::PlayerHealth;

/// Actor value index for Health.
const ACTOR_VALUE_HEALTH: i32 = 16;

/// `MGEF` archetype for a value modifier.
const ARCHETYPE_VALUE_MODIFIER: u32 = 0;

/// `MGEF` archetype for a value and body-part modifier.
const ARCHETYPE_VALUE_AND_PARTS: u32 = 34;

/// `MGEF` flag for a detrimental effect.
const MGEF_DETRIMENTAL: u32 = 0x04;

/// `CTDA` function for Hardcore mode.
const FUNCTION_IS_HARDCORE: u32 = 586;

/// `CTDA` function for a perk check.
const FUNCTION_HAS_PERK: u32 = 449;

/// `CTDA` target that means the item user.
const RUN_ON_SUBJECT: u32 = 0;

/// `EFIT` effect type that targets the user.
const EFFECT_TYPE_SELF: u32 = 0;

/// Timed restore-health effects active on the player.
#[derive(Debug, Default, Resource)]
pub struct ActiveAidEffects {
    /// Effects still running.
    effects: Vec<ActiveAidEffect>,
}

impl ActiveAidEffects {
    /// Returns the active effects for saving.
    #[must_use]
    pub fn snapshot(&self) -> Vec<ActiveAidEffect> {
        self.effects.clone()
    }

    /// Replaces the active effects after loading.
    pub fn restore(&mut self, effects: Vec<ActiveAidEffect>) {
        self.effects = effects;
    }
}

/// One restore-health rate and its remaining seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActiveAidEffect {
    /// Health restored per second.
    pub rate: f32,

    /// Seconds left.
    pub remaining: f32,
}

/// The health an aid item supplied.
#[derive(Debug, Clone, Copy, Default)]
pub struct AidResult {
    /// Total health the effects can restore.
    pub restored: f32,

    /// Longest timed duration in seconds, or zero for an instant effect.
    pub timed_seconds: f32,
}

/// Applies an aid item's restore-health effects.
pub fn apply_aid(
    order: Option<&PluginLoadOrder>,
    item: FormId,
    health: &mut PlayerHealth,
    active: &mut ActiveAidEffects,
) -> AidResult {
    let Some(order) = order else {
        return AidResult::default();
    };
    let Some(plugin) = order.order.plugins().first() else {
        return AidResult::default();
    };
    let Some((base_plugin, local)) = resolve_record(order.order.as_ref(), plugin, item) else {
        return AidResult::default();
    };
    let Ok(Some(Record::Model { model_record })) = base_plugin.record(local) else {
        return AidResult::default();
    };
    let Some(ingestible) = model_record.ingestible else {
        return AidResult::default();
    };

    let context = ConditionContext::current();
    let mut instant = 0.0;
    let mut timed_total = 0.0;
    let mut timed_seconds = 0.0_f32;

    for effect in &ingestible.effects {
        if !restores_health(order.order.as_ref(), base_plugin, effect, &context) {
            continue;
        }

        let magnitude = effect.magnitude as f32;

        if effect.duration == 0 {
            instant += magnitude;
        } else {
            let duration = effect.duration as f32;
            timed_total += magnitude * duration;
            timed_seconds = timed_seconds.max(duration);
            active.effects.push(ActiveAidEffect {
                rate: magnitude,
                remaining: duration,
            });
        }
    }

    if instant > 0.0 {
        health.current = (health.current + instant).min(health.max);
    }

    AidResult {
        restored: instant + timed_total,
        timed_seconds,
    }
}

/// Advances timed restore-health effects.
pub fn tick_aid_effects(
    time: Res<Time>,
    mut health: ResMut<PlayerHealth>,
    mut active: ResMut<ActiveAidEffects>,
) {
    if active.effects.is_empty() {
        return;
    }

    if health.is_dead() {
        active.effects.clear();

        return;
    }

    let delta = time.delta_secs();

    for effect in &mut active.effects {
        let step = delta.min(effect.remaining);

        if step > 0.0 {
            health.current = (health.current + effect.rate * step).min(health.max);
            effect.remaining -= step;
        }
    }

    active.effects.retain(|effect| effect.remaining > 0.0);
}

/// Returns whether one effect restores the user's health.
fn restores_health(
    order: &LoadOrder,
    source: &Plugin,
    effect: &IngestibleEffect,
    context: &ConditionContext,
) -> bool {
    if effect.effect_type != EFFECT_TYPE_SELF || effect.magnitude == 0 {
        return false;
    }

    if !conditions_hold(&effect.conditions, context) {
        return false;
    }

    let Some((effect_plugin, local)) = resolve_record(order, source, effect.magic_effect) else {
        return false;
    };
    let Ok(Some(Record::MagicEffect { magic_effect })) = effect_plugin.record(local) else {
        return false;
    };

    magic_effect.actor_value == ACTOR_VALUE_HEALTH
        && matches!(
            magic_effect.archetype,
            ARCHETYPE_VALUE_MODIFIER | ARCHETYPE_VALUE_AND_PARTS
        )
        && magic_effect.flags & MGEF_DETRIMENTAL == 0
}

/// The state conditions are evaluated against.
struct ConditionContext {
    /// Whether Hardcore mode is active.
    hardcore: bool,

    /// Perks the player owns.
    perks: &'static [FormId],
}

impl ConditionContext {
    /// Returns the current player condition state.
    ///
    /// Hardcore mode and perks are not implemented yet, so both sources read
    /// as absent. Their sources are tracked by #401.
    fn current() -> Self {
        Self {
            hardcore: false,
            perks: &[],
        }
    }
}

/// Returns whether every condition group holds.
fn conditions_hold(conditions: &[Condition], context: &ConditionContext) -> bool {
    let Some((first, rest)) = conditions.split_first() else {
        return true;
    };
    let mut result = condition_holds(first, context);
    let mut previous_or = first.or;

    for condition in rest {
        let value = condition_holds(condition, context);
        result = if previous_or {
            result || value
        } else {
            result && value
        };
        previous_or = condition.or;
    }

    result
}

/// Returns whether one condition holds.
///
/// Conditions that need a global or a function this slice does not evaluate
/// fail closed, so an unknown effect is not applied by mistake.
fn condition_holds(condition: &Condition, context: &ConditionContext) -> bool {
    if condition.run_on != RUN_ON_SUBJECT {
        return false;
    }

    let left = match condition.function {
        FUNCTION_IS_HARDCORE => f32::from(u8::from(context.hardcore)),
        FUNCTION_HAS_PERK => f32::from(u8::from(
            context
                .perks
                .contains(&FormId::from_raw(condition.parameter_1)),
        )),
        _ => return false,
    };
    let Some(right) = literal_value(condition.value) else {
        return false;
    };

    compare(condition.comparison, left, right)
}

/// Returns a condition's literal comparison value.
fn literal_value(value: ConditionValue) -> Option<f32> {
    match value {
        ConditionValue::Literal { value } => Some(value),
        ConditionValue::Global { .. } => None,
    }
}

/// Compares a condition's function value.
fn compare(comparison: ConditionComparison, left: f32, right: f32) -> bool {
    match comparison {
        ConditionComparison::Equal => (left - right).abs() < f32::EPSILON,
        ConditionComparison::NotEqual => (left - right).abs() >= f32::EPSILON,
        ConditionComparison::Greater => left > right,
        ConditionComparison::GreaterOrEqual => left >= right,
        ConditionComparison::Less => left < right,
        ConditionComparison::LessOrEqual => left <= right,
        ConditionComparison::Unknown => false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use super::*;

    fn condition(function: u32, comparison: ConditionComparison, value: f32) -> Condition {
        Condition {
            comparison,
            value: ConditionValue::Literal { value },
            function,
            parameter_1: 0,
            parameter_2: 0,
            run_on: RUN_ON_SUBJECT,
            reference: FormId::from_raw(0),
            or: false,
        }
    }

    #[test]
    fn hardcore_and_perk_conditions_follow_the_current_context() {
        let context = ConditionContext::current();

        assert!(condition_holds(
            &condition(FUNCTION_IS_HARDCORE, ConditionComparison::Equal, 0.0),
            &context,
        ));
        assert!(!condition_holds(
            &condition(FUNCTION_IS_HARDCORE, ConditionComparison::Equal, 1.0),
            &context,
        ));
        assert!(condition_holds(
            &condition(FUNCTION_HAS_PERK, ConditionComparison::Equal, 0.0),
            &context,
        ));
    }

    fn retail_order() -> Option<PluginLoadOrder> {
        let data_dir = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
        let base_master = Path::new(&data_dir).join("FalloutNV.esm");
        let bytes = std::fs::read(base_master).ok()?;
        let plugin = Plugin::open("FalloutNV.esm", bytes).ok()?;
        let order = LoadOrder::new(vec![plugin]).ok()?;

        Some(PluginLoadOrder {
            order: Arc::new(order),
        })
    }

    fn use_retail_aid(
        order: &PluginLoadOrder,
        item: u32,
    ) -> (AidResult, PlayerHealth, ActiveAidEffects) {
        let mut health = PlayerHealth {
            current: 100.0,
            max: 200.0,
        };
        let mut active = ActiveAidEffects::default();
        let result = apply_aid(
            Some(order),
            FormId::from_raw(item),
            &mut health,
            &mut active,
        );

        (result, health, active)
    }

    #[test]
    fn stimpak_restores_its_recorded_instant_amount() {
        let Some(order) = retail_order() else {
            return;
        };
        let (result, health, active) = use_retail_aid(&order, 0x0001_5169);

        assert!((result.restored - 30.0).abs() < 0.001);
        assert_eq!(result.timed_seconds, 0.0);
        assert!((health.current - 130.0).abs() < 0.001);
        assert!(active.effects.is_empty());
    }

    #[test]
    fn bighorner_steak_uses_its_timed_restore() {
        let Some(order) = retail_order() else {
            return;
        };
        let (result, health, active) = use_retail_aid(&order, 0x0017_5AA8);

        assert!((result.restored - 20.0).abs() < 0.001);
        assert!((result.timed_seconds - 10.0).abs() < 0.001);
        assert!((health.current - 100.0).abs() < 0.001);
        assert_eq!(active.effects.len(), 1);
    }

    #[test]
    fn conditions_combine_with_and_and_or() {
        let context = ConditionContext::current();
        let mut first = condition(FUNCTION_IS_HARDCORE, ConditionComparison::Equal, 1.0);
        let second = condition(FUNCTION_IS_HARDCORE, ConditionComparison::Equal, 0.0);

        assert!(!conditions_hold(&[first, second], &context));

        first.or = true;
        assert!(conditions_hold(&[first, second], &context));
    }
}
