//! Shared helpers for world host query and edit implementations.

use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, Position};
use openfnv_data::{LockData, Transform};
use openfnv_world::{CellHandle, World};

use super::super::super::error::ScriptError;
use super::super::super::state::{LockState, SharedState};
use super::super::{HostAdapter, PLAYER_REFERENCE, ScriptView};
use crate::host::actor::support as actor_support;

/// Radius of the ring used for extra references placed by one spawn command.
pub(super) const SPAWN_RING_RADIUS: f32 = 100.0;

/// Angle step between consecutive references on the spawn ring.
pub(super) const SPAWN_RING_STEP: f32 = std::f32::consts::FRAC_PI_4;

/// Cell that owns and receives references spawned by one command.
pub(super) struct OwnerCell {
    /// Cell that owns and receives the spawned references.
    pub(super) cell: CellHandle,
}

/// Effective placement and cell receiving references spawned by a command.
pub(super) struct OwnerPlacement {
    /// Effective transform of the spawn owner after script overrides.
    pub(super) transform: Transform,

    /// Cell owning the spawned references.
    pub(super) cell_link: OwnerCell,
}

impl Deref for OwnerPlacement {
    type Target = OwnerCell;

    fn deref(&self) -> &Self::Target {
        &self.cell_link
    }
}

impl DerefMut for OwnerPlacement {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cell_link
    }
}

/// Record defaults needed by script state queries.
pub(super) struct RecordDefaults {
    /// Whether the reference record is open by default.
    pub(super) open_by_default: bool,

    /// Initial lock data decoded from `XLOC`.
    pub(super) lock: Option<LockData>,
}

impl RecordDefaults {
    /// Reads default open and lock fields from a placed reference record.
    pub(super) fn read(world: &World, form: FormId) -> Result<Self, ScriptError> {
        require_reference(world, form)?;

        Ok(Self {
            open_by_default: world.reference_open_by_default(form).unwrap_or(false),
            lock: world.reference_lock_data(form),
        })
    }
}

impl HostAdapter<'_> {
    /// Returns the effective placement and cell of a spawn owner.
    pub(super) fn owner_placement(
        &self,
        owner: FormId,
    ) -> Result<Option<OwnerPlacement>, ScriptError> {
        let transform =
            super::super::adapter::effective_transform(self.world, self.view, self.shared, owner);
        let cell = if owner == PLAYER_REFERENCE {
            self.view
                .player_cell
                .and_then(|id| self.world.cell_by_id(id))
        } else {
            let Some(handle) = self.world.form(owner) else {
                return Ok(None);
            };

            self.world
                .reference_by_form(handle)
                .and_then(|handle| self.world.reference(handle))
                .map(|reference| reference.cell())
        };

        Ok(transform.zip(cell).map(|(transform, cell)| OwnerPlacement {
            transform,
            cell_link: OwnerCell { cell },
        }))
    }

    /// Returns a reference's lock override or record lock state.
    pub(super) fn lock_state(&self, form: FormId) -> Result<Option<LockState>, ScriptError> {
        if let Some(lock) = self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.lock)
        {
            return Ok(Some(lock));
        }

        if form == PLAYER_REFERENCE {
            return Ok(None);
        }

        let defaults = RecordDefaults::read(self.world, form)?;

        Ok(defaults.lock.map(|lock| LockState {
            level: lock.level,
            locked: lock.locked,
            broken_stage: lock.broken_stage,
        }))
    }
}

/// Rejects non-player forms that are not placed references.
pub(crate) fn require_reference(world: &World, form: FormId) -> Result<(), ScriptError> {
    if world.has_reference(form) {
        Ok(())
    } else {
        Err(ScriptError::MissingReference)
    }
}

/// Reads one optional reference link field after validating the reference.
pub(super) fn optional_reference_field(
    world: &World,
    form: FormId,
    getter: fn(&World, FormId) -> Option<FormId>,
) -> Result<Option<FormId>, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(None);
    }

    require_reference(world, form)?;

    Ok(getter(world, form))
}

/// Accepts the player or one placed reference for state overrides.
pub(super) fn require_target(world: &World, form: FormId) -> Result<(), ScriptError> {
    if form == PLAYER_REFERENCE || world.has_reference(form) {
        Ok(())
    } else {
        Err(ScriptError::MissingReference)
    }
}

/// Returns a reference's cell handle for queries.
pub(super) fn reference_cell(
    world: &World,
    view: &ScriptView,
    form: FormId,
) -> Result<Option<CellHandle>, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(view.player_cell.and_then(|id| world.cell_by_id(id)));
    }

    if !world.has_reference(form) {
        return Err(ScriptError::MissingReference);
    }

    let handle = world.form(form).ok_or(ScriptError::MissingReference)?;
    let cell = world
        .reference_by_form(handle)
        .and_then(|handle| world.reference(handle))
        .map(|reference| reference.cell());

    Ok(cell)
}

/// Returns the base form of a player or placed reference.
pub(super) fn reference_base(world: &World, form: FormId) -> Result<Option<FormId>, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(None);
    }

    require_reference(world, form)?;

    Ok(world.reference_base(form))
}

/// Returns whether an actor's parent cell recognizes that actor as its owner.
pub(crate) fn in_my_owned_cell(
    world: &World,
    shared: &SharedState,
    view: &ScriptView,
    form: FormId,
) -> Result<bool, ScriptError> {
    if !actor_support::target_is_actor(world, form) {
        return Ok(false);
    }

    let Some(cell) = reference_cell(world, view, form)? else {
        return Ok(false);
    };
    let Some(owner) = world.cell_owner(cell) else {
        return Ok(false);
    };
    let base = if form == PLAYER_REFERENCE {
        Some(actor_support::PLAYER_BASE)
    } else {
        world.reference_base(form)
    };

    if base == Some(owner) {
        return Ok(true);
    }

    let required = world.cell_owner_rank(cell).unwrap_or(0);
    let rank = actor_support::faction_rank(world, shared, form, owner);

    Ok(rank >= required)
}

/// Returns a spawn position for one placed reference in a ring.
pub(super) fn spawn_position(
    transform: &Transform,
    index: i32,
    distance: i32,
    direction: i32,
    start_angle: f32,
) -> Position {
    let mut position = transform.position;

    if distance != 0 {
        let (sine, cosine) = transform.rotation.yaw.sin_cos();
        let (axis_x, axis_y) = match direction {
            2 | 3 => (cosine, -sine),
            _ => (sine, cosine),
        };
        let sign = if matches!(direction, 1 | 2) {
            -1.0
        } else {
            1.0
        };
        let offset = distance as f32 * sign;
        position.x += axis_x * offset;
        position.y += axis_y * offset;
    }

    if index > 0 {
        let angle = start_angle + (index - 1) as f32 * SPAWN_RING_STEP;
        position.x += angle.cos() * SPAWN_RING_RADIUS;
        position.y += angle.sin() * SPAWN_RING_RADIUS;
    }

    position
}
