//! Actor value, health and level edit implementation.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::actor_state::ActorValueLayers;
use super::super::super::error::ScriptError;
use super::support::{condition_values, current_value, require_actor};
use super::{ActorValueEditHost, HostAdapter};

impl HostAdapter<'_> {
    /// Validates an actor and returns its mutable runtime state entry.
    fn actor_edit_state(
        &mut self,
        form: FormId,
    ) -> Result<&mut crate::actor_state::ActorState, ScriptError> {
        require_actor(self.world, form)?;

        Ok(self.shared.actor_state.actors.entry(form).or_default())
    }
}

impl ActorValueEditHost for HostAdapter<'_> {
    fn set_actor_value(
        &mut self,
        form: FormId,
        value: ActorValue,
        amount: f32,
    ) -> Result<(), ScriptError> {
        if let Some(layers) = self.modifiable_layers(form, value)? {
            layers.base = Some(amount);
        }

        Ok(())
    }

    fn mod_actor_value(
        &mut self,
        target: FormId,
        stat: ActorValue,
        delta: f32,
    ) -> Result<(), ScriptError> {
        let Some(layers) = self.modifiable_layers(target, stat)? else {
            return Ok(());
        };
        layers.permanent += delta;

        Ok(())
    }

    fn force_actor_value(
        &mut self,
        form: FormId,
        value: ActorValue,
        target: f32,
    ) -> Result<(), ScriptError> {
        require_actor(self.world, form)?;

        if !value.is_modifiable() {
            return Ok(());
        }

        let current = current_value(self.world, self.shared, form, value);
        let state = self.shared.actor_state.actors.entry(form).or_default();
        state.layers(value).permanent += target - current;

        Ok(())
    }

    fn damage_actor_value(
        &mut self,
        form: FormId,
        value: ActorValue,
        damage_amount: f32,
    ) -> Result<(), ScriptError> {
        {
            let Some(layers) = self.modifiable_layers(form, value)? else {
                return Ok(());
            };
            layers.damage += damage_amount.abs();
        }

        if value == ActorValue::Health && !self.invulnerable(form) {
            let current = current_value(self.world, self.shared, form, ActorValue::Health);

            if current <= 0.0 {
                self.mark_dead(form, None);
            }
        }

        Ok(())
    }

    fn restore_actor_value(
        &mut self,
        target: FormId,
        stat: ActorValue,
        restore_amount: f32,
    ) -> Result<(), ScriptError> {
        if let Some(layers) = self.modifiable_layers(target, stat)? {
            layers.damage = (layers.damage - restore_amount.abs()).max(0.0);
        }

        Ok(())
    }

    fn reset_health(&mut self, form: FormId) -> Result<(), ScriptError> {
        let state = self.actor_edit_state(form)?;

        for &value in condition_values() {
            state.layers(value).damage = 0.0;
        }

        Ok(())
    }

    fn set_actor_level(
        &mut self,
        form: FormId,
        level: i32,
        use_calc: bool,
        minimum: Option<i32>,
        maximum: Option<i32>,
    ) -> Result<(), ScriptError> {
        let state = self.actor_edit_state(form)?;
        state.level_overrides.level_override = Some(clamp_level(level));

        if use_calc {
            state.level_overrides.level_pc_mult = Some(true);
        }

        if let Some(value) = minimum {
            state.level_overrides.level_calc_min = Some(clamp_level(value));
        }

        if let Some(value) = maximum {
            state.level_overrides.level_calc_max = Some(clamp_level(value));
        }

        Ok(())
    }
}

impl HostAdapter<'_> {
    /// Validates an actor and returns layers for one modifiable actor value.
    fn modifiable_layers(
        &mut self,
        form: FormId,
        value: ActorValue,
    ) -> Result<Option<&mut ActorValueLayers>, ScriptError> {
        require_actor(self.world, form)?;

        if !value.is_modifiable() {
            return Ok(None);
        }

        Ok(Some(
            self.shared
                .actor_state
                .actors
                .entry(form)
                .or_default()
                .layers(value),
        ))
    }
}

/// Clamps a level value to the unsigned 16-bit actor base field.
fn clamp_level(level: i32) -> u16 {
    level.clamp(0, i32::from(u16::MAX)) as u16
}
