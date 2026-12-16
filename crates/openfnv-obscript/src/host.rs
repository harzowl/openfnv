//! Session-facing script host trait, view and reference/global state.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::{Rotation, Transform, Vector3};
use openfnv_world::World;

use super::error::ScriptError;

/// Script-level form ID that names the player reference in compiled data.
pub(super) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Degrees per radian used by `GetAngle`.
const DEGREES_PER_RADIAN: f64 = 180.0 / std::f64::consts::PI;

/// One script-driven activator reference that should render now.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveActivator {
    /// Model path relative to `Data\Meshes`.
    pub model: String,

    /// Placed world position and rotation.
    pub transform: Transform,

    /// Uniform reference scale.
    pub scale: f32,
}

/// Read-only session inputs the script host exposes to commands.
#[derive(Clone, Copy)]
pub struct ScriptView {
    /// Player reference origin at the actor's feet.
    pub feet: [f32; 3],

    /// Player reference rotation in record angle order.
    pub rotation: Rotation,

    /// Whether the player's current cell is an interior cell.
    pub interior: bool,

    /// Whether the sky's rain condition currently holds.
    pub raining: bool,
}

/// Command side of the script VM, implemented by the session host adapter.
pub trait ScriptHost {
    /// Returns whether the sky's rain condition holds.
    fn is_raining(&self) -> bool;

    /// Returns the time value for `GetSecondsPassed`.
    fn seconds_passed(&self) -> f64;

    /// Reads a global variable by form ID.
    fn global_value(&self, form: FormId) -> Result<f64, ScriptError>;

    /// Writes a global variable float value.
    fn set_global(&mut self, form: FormId, value: f32) -> Result<(), ScriptError>;

    /// Reads a reference's world position.
    fn reference_position(&self, form: FormId) -> Result<[f32; 3], ScriptError>;

    /// Reads a reference's rotation as X, Y and Z degrees.
    fn reference_angles(&self, form: FormId) -> Result<[f64; 3], ScriptError>;

    /// Returns whether a reference is disabled.
    fn reference_disabled(&self, form: FormId) -> Result<bool, ScriptError>;

    /// Enables or disables a reference.
    fn set_reference_enabled(&mut self, form: FormId, enabled: bool) -> Result<(), ScriptError>;

    /// Moves a reference to a target plus offsets.
    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: [f32; 3],
    ) -> Result<(), ScriptError>;

    /// Returns whether a reference's cell is an interior cell.
    fn is_in_interior(&self, form: FormId) -> Result<bool, ScriptError>;
}

/// Dynamic state written by scripts, shared across instances.
#[derive(Default)]
pub(super) struct SharedState {
    /// Global variable overrides keyed by form.
    pub(super) globals: BTreeMap<FormId, f32>,

    /// Reference enabled and transform overrides keyed by form.
    pub(super) references: BTreeMap<FormId, ReferenceState>,
}

/// Script-written state for one placed reference.
#[derive(Default)]
pub(super) struct ReferenceState {
    /// Explicit enabled state set by `Enable` or `Disable`.
    pub(super) enabled: Option<bool>,

    /// Replacement transform set by `MoveTo`.
    pub(super) transform: Option<Transform>,
}

/// Host implementation over one immutable session view and shared script state.
pub(super) struct HostAdapter<'a> {
    /// World queried for forms and initial reference state.
    pub(super) world: &'a World,

    /// Player pose, interior mode and weather condition.
    pub(super) view: &'a ScriptView,

    /// Mutable global and reference overrides.
    pub(super) shared: &'a mut SharedState,

    /// Time returned by `GetSecondsPassed` during the current run.
    pub(super) seconds_passed: f64,
}

impl HostAdapter<'_> {
    /// Resolves a placed reference form to its world handle.
    fn reference_of(
        &self,
        form: FormId,
    ) -> Option<(&openfnv_world::Reference, openfnv_world::ReferenceHandle)> {
        let base = self.world.form(form)?;
        let handle = self.world.reference_by_form(base)?;

        self.world.reference(handle).map(|value| (value, handle))
    }

    /// Returns an error when a non-player form is not a placed reference.
    fn require_reference(&self, form: FormId) -> Result<(), ScriptError> {
        self.reference_of(form)
            .map(|_| ())
            .ok_or(ScriptError::MissingReference)
    }

    /// Returns the effective transform of a reference, including overrides.
    fn effective_transform(&self, form: FormId) -> Option<Transform> {
        if form == PLAYER_REFERENCE {
            return Some(Transform::new(
                Vector3::from_array(self.view.feet),
                self.view.rotation,
            ));
        }

        let (reference, _) = self.reference_of(form)?;

        if let Some(transform) = self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.transform)
        {
            return Some(transform);
        }

        Some(reference.data().transform)
    }
}

impl ScriptHost for HostAdapter<'_> {
    fn is_raining(&self) -> bool {
        self.view.raining
    }

    fn seconds_passed(&self) -> f64 {
        self.seconds_passed
    }

    fn global_value(&self, form: FormId) -> Result<f64, ScriptError> {
        if let Some(value) = self.shared.globals.get(&form) {
            return Ok(f64::from(*value));
        }

        let global = self
            .world
            .form(form)
            .and_then(|handle| self.world.global_data(handle))
            .ok_or(ScriptError::MissingReference)?;

        Ok(f64::from(global.value))
    }

    fn set_global(&mut self, form: FormId, value: f32) -> Result<(), ScriptError> {
        let exists = self
            .world
            .form(form)
            .and_then(|handle| self.world.global_data(handle))
            .is_some();

        if !exists {
            return Err(ScriptError::MissingReference);
        }

        self.shared.globals.insert(form, value);

        Ok(())
    }

    fn reference_position(&self, form: FormId) -> Result<[f32; 3], ScriptError> {
        self.effective_transform(form)
            .map(|transform| transform.position.to_array())
            .ok_or(ScriptError::MissingReference)
    }

    // TODO(#371): confirm the player GetAngle X sign and rotation mapping
    // against the retail oracle.
    fn reference_angles(&self, form: FormId) -> Result<[f64; 3], ScriptError> {
        let transform = self
            .effective_transform(form)
            .ok_or(ScriptError::MissingReference)?;
        let rotation = transform.rotation;

        Ok([
            f64::from(rotation.pitch) * DEGREES_PER_RADIAN,
            f64::from(rotation.roll) * DEGREES_PER_RADIAN,
            f64::from(rotation.yaw) * DEGREES_PER_RADIAN,
        ])
    }

    fn reference_disabled(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(false);
        }

        let (_, handle) = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;
        let enabled = self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.enabled)
            .unwrap_or_else(|| self.world.reference_enabled(handle));

        Ok(!enabled)
    }

    fn set_reference_enabled(&mut self, form: FormId, enabled: bool) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(());
        }

        self.require_reference(form)?;
        self.shared.references.entry(form).or_default().enabled = Some(enabled);

        Ok(())
    }

    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: [f32; 3],
    ) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(());
        }

        self.require_reference(form)?;

        let target_transform = self
            .effective_transform(target)
            .ok_or(ScriptError::MissingReference)?;
        let current = self
            .effective_transform(form)
            .ok_or(ScriptError::MissingReference)?;
        let position = Vector3::new(
            target_transform.position.x + offset[0],
            target_transform.position.y + offset[1],
            target_transform.position.z + offset[2],
        );
        let rotation = Rotation::new(0.0, current.rotation.roll, target_transform.rotation.yaw);

        self.shared.references.entry(form).or_default().transform =
            Some(Transform::new(position, rotation));

        Ok(())
    }

    fn is_in_interior(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(self.view.interior);
        }

        let (reference, _) = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;
        let cell = self
            .world
            .cell(reference.cell())
            .ok_or(ScriptError::MissingReference)?;

        Ok(cell.worldspace().is_none())
    }
}
