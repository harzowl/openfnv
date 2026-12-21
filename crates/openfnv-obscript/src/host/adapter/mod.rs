//! World-backed script host adapter and reference operations.

mod core;

use openfnv_core::FormId;
use openfnv_data::Transform;
use openfnv_world::World;

use super::super::error::ScriptError;
use super::super::state::SharedState;
use super::{PLAYER_REFERENCE, ScriptView};

pub(super) use super::adapter_helpers::effective_transform;

/// Degrees per radian used by `GetAngle` and `SetAngle`.
pub(super) const DEGREES_PER_RADIAN: f64 = 180.0 / std::f64::consts::PI;

/// Resolved placed reference paired with the world link that locates it.
pub(crate) struct PlacedReference<'a> {
    /// Reference record data for the requested form.
    pub(crate) reference: &'a openfnv_world::Reference,

    /// World link locating the reference within its cell.
    pub(crate) link: openfnv_world::ReferenceLink,
}

impl std::ops::Deref for PlacedReference<'_> {
    type Target = openfnv_world::ReferenceLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for PlacedReference<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

/// Elapsed script time and processor count carried by one host adapter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AdapterTiming {
    /// Time returned by `GetSecondsPassed` during the current run.
    pub(crate) seconds_passed: f64,

    /// Logical processor count selecting the queued script task path.
    pub(crate) processor_count: u32,
}

/// Host implementation over one session view, mutable world and shared script state.
pub(crate) struct HostAdapter<'a> {
    /// World queried and edited by script commands.
    pub(crate) world: &'a mut World,

    /// Player pose, interior mode and weather condition.
    pub(crate) view: &'a ScriptView,

    /// Mutable global and reference overrides.
    pub(crate) shared: &'a mut SharedState,

    /// Elapsed script time and processor count.
    pub(crate) timing: AdapterTiming,
}

impl std::ops::Deref for HostAdapter<'_> {
    type Target = AdapterTiming;

    fn deref(&self) -> &Self::Target {
        &self.timing
    }
}

impl std::ops::DerefMut for HostAdapter<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.timing
    }
}

impl<'a> HostAdapter<'a> {
    /// Builds a host adapter with zero elapsed script time.
    pub(crate) fn with_default_timing(
        world: &'a mut World,
        view: &'a ScriptView,
        shared: &'a mut SharedState,
        processor_count: u32,
    ) -> Self {
        Self {
            world,
            view,
            shared,
            timing: AdapterTiming {
                seconds_passed: 0.0,
                processor_count,
            },
        }
    }

    /// Builds an adapter reporting explicit elapsed seconds for a scheduled run.
    pub(crate) fn timed(
        world: &'a mut World,
        view: &'a ScriptView,
        shared: &'a mut SharedState,
        seconds_passed: f64,
        processor_count: u32,
    ) -> Self {
        Self {
            world,
            view,
            shared,
            timing: AdapterTiming {
                seconds_passed,
                processor_count,
            },
        }
    }
}

impl HostAdapter<'_> {
    /// Resolves a placed reference form to its record and world handle.
    pub(crate) fn reference_of(&self, form: FormId) -> Option<PlacedReference<'_>> {
        let base = self.world.form(form)?;
        let handle = self.world.reference_by_form(base)?;

        self.world
            .reference(handle)
            .map(|reference| PlacedReference {
                reference,
                link: openfnv_world::ReferenceLink::new(handle),
            })
    }

    /// Returns an error when a non-player form is not a placed reference.
    pub(crate) fn require_reference(&self, form: FormId) -> Result<(), ScriptError> {
        self.reference_of(form)
            .map(|_| ())
            .ok_or(ScriptError::MissingReference)
    }

    /// Returns the effective transform of a reference, including overrides.
    pub(crate) fn effective_transform(&self, form: FormId) -> Option<Transform> {
        if form == PLAYER_REFERENCE {
            return Some(
                self.shared
                    .presentation
                    .player_transform
                    .unwrap_or_else(|| Transform::new(self.view.feet, self.view.rotation)),
            );
        }

        let placed = self.reference_of(form)?;

        if let Some(transform) = self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.transform)
        {
            return Some(transform);
        }

        Some(placed.reference.data().transform)
    }

    /// Returns the base enabled state before pending action lists apply.
    pub(crate) fn base_enabled(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(true);
        }

        let placed = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;

        Ok(self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.enabled)
            .unwrap_or_else(|| self.world.reference_enabled(placed.handle)))
    }
}
