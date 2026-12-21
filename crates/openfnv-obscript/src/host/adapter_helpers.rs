//! Reference movement, transforms and quest validation helpers for the adapter.

use openfnv_core::{FormId, Offset, Radians};
use openfnv_data::{Rotation, Transform};
use openfnv_world::World;

use super::super::error::ScriptError;
use super::super::state::{ObjectiveRuntime, QuestRuntime, SharedState};
use super::adapter::HostAdapter;
use super::{PLAYER_REFERENCE, ScriptView};

/// Applies a move immediately using the shared reference overrides.
pub(crate) fn perform_move(
    world: &World,
    view: &ScriptView,
    shared: &mut SharedState,
    form: FormId,
    target: FormId,
    offset: Offset,
) -> Result<(), ScriptError> {
    let target_transform =
        effective_transform(world, view, shared, target).ok_or(ScriptError::MissingReference)?;
    let current =
        effective_transform(world, view, shared, form).ok_or(ScriptError::MissingReference)?;
    let transform = moved_transform(target_transform, current, offset);
    shared
        .reference_state
        .references
        .entry(form)
        .or_default()
        .transform = Some(transform);

    Ok(())
}

/// Returns the destination transform for a move to a target plus offset.
pub(super) fn moved_transform(target: Transform, current: Transform, offset: Offset) -> Transform {
    let position = target.position.offset_by(offset);
    let rotation = Rotation::new(
        Radians::new(0.0),
        Radians::new(current.rotation.roll),
        Radians::new(target.rotation.yaw),
    );

    Transform::new(position, rotation)
}

/// Returns a reference's effective transform including script overrides.
pub(crate) fn effective_transform(
    world: &World,
    view: &ScriptView,
    shared: &SharedState,
    form: FormId,
) -> Option<Transform> {
    if form == PLAYER_REFERENCE {
        return Some(Transform::new(view.feet, view.rotation));
    }

    if let Some(transform) = shared
        .reference_state
        .references
        .get(&form)
        .and_then(|state| state.transform)
    {
        return Some(transform);
    }

    let base = world.form(form)?;
    let handle = world.reference_by_form(base)?;
    let reference = world.reference(handle)?;

    Some(reference.data().transform)
}

/// Returns a reference's effective scale including script overrides.
pub(super) fn effective_scale(
    world: &World,
    shared: &SharedState,
    form: FormId,
) -> Result<f32, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(shared.presentation.player_scale.unwrap_or(1.0));
    }

    if let Some(scale) = shared
        .reference_state
        .references
        .get(&form)
        .and_then(|state| state.scale)
    {
        return Ok(scale);
    }

    let base = world.form(form).ok_or(ScriptError::MissingReference)?;
    let handle = world
        .reference_by_form(base)
        .ok_or(ScriptError::MissingReference)?;
    let reference = world
        .reference(handle)
        .ok_or(ScriptError::MissingReference)?;

    Ok(reference.data().scale)
}

/// Requires one loaded quest form.
pub(super) fn require_quest(world: &World, quest: FormId) -> Result<(), ScriptError> {
    let exists = world
        .form(quest)
        .and_then(|handle| world.quest_data(handle))
        .is_some();

    if exists {
        Ok(())
    } else {
        Err(ScriptError::MissingReference)
    }
}

impl HostAdapter<'_> {
    /// Updates a reference transform while preserving its other components.
    pub(super) fn update_transform(
        &mut self,
        form: FormId,
        update: impl FnOnce(&mut Transform),
    ) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            let mut transform = self
                .shared
                .presentation
                .player_transform
                .unwrap_or_else(|| Transform::new(self.view.feet, self.view.rotation));
            update(&mut transform);
            self.shared.presentation.player_transform = Some(transform);

            return Ok(());
        }

        self.require_reference(form)?;

        let mut transform = self
            .effective_transform(form)
            .ok_or(ScriptError::MissingReference)?;
        update(&mut transform);
        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .transform = Some(transform);

        Ok(())
    }

    /// Validates that a quest form exists in the loaded world.
    pub(super) fn check_quest(&self, quest: FormId) -> Result<(), ScriptError> {
        require_quest(self.world, quest)
    }

    /// Returns runtime state for a loaded quest.
    pub(super) fn quest_state(&self, quest: FormId) -> Result<Option<&QuestRuntime>, ScriptError> {
        self.check_quest(quest)?;

        Ok(self.shared.quest_state.quests.get(&quest))
    }

    /// Returns mutable runtime state for a loaded quest, creating it when absent.
    pub(super) fn entry_quest(&mut self, quest: FormId) -> Result<&mut QuestRuntime, ScriptError> {
        self.check_quest(quest)?;

        Ok(self.shared.quest_state.quests.entry(quest).or_default())
    }

    /// Returns one objective's runtime state when the quest and index are valid.
    pub(super) fn objective_state(
        &self,
        quest: FormId,
        objective: i32,
    ) -> Result<Option<&ObjectiveRuntime>, ScriptError> {
        self.check_quest(quest)?;

        let Ok(objective) = u16::try_from(objective) else {
            return Ok(None);
        };

        Ok(self
            .shared
            .quest_state
            .quests
            .get(&quest)
            .and_then(|state| state.objectives.get(&objective)))
    }

    /// Returns mutable runtime state for one objective after validating its index.
    pub(super) fn objective_entry(
        &mut self,
        quest: FormId,
        objective: i32,
    ) -> Result<&mut ObjectiveRuntime, ScriptError> {
        self.check_quest(quest)?;

        let objective = u16::try_from(objective).map_err(|_| ScriptError::BadArguments)?;

        Ok(self
            .shared
            .quest_state
            .quests
            .entry(quest)
            .or_default()
            .objectives
            .entry(objective)
            .or_default())
    }

    /// Returns one objective flag, choosing completion over display.
    pub(super) fn objective_flag(
        &self,
        quest: FormId,
        objective: i32,
        completed: bool,
    ) -> Result<bool, ScriptError> {
        Ok(self
            .objective_state(quest, objective)?
            .is_some_and(|state| {
                if completed {
                    state.completed
                } else {
                    state.displayed
                }
            }))
    }

    /// Records one quest in the pending stop queue once.
    pub(super) fn request_quest_stop(&mut self, quest: FormId) {
        if !self.shared.quest_state.quest_stops.contains(&quest) {
            self.shared.quest_state.quest_stops.push(quest);
        }
    }
}
