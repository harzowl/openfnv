//! AI package selection, travel state, facing and active idle presentation.

use std::collections::BTreeMap;

use openfnv_core::{FormId, Position, Seconds};
use openfnv_data::{DialogueCondition, Package, Transform};
use openfnv_obscript::ScriptAction;

use super::Session;
use super::conditions::evaluate_conditions;
use super::player::walk_speed_for;

mod facing;
mod movement;
mod path;

/// Player reference form used by package conditions.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Distance at which a package destination counts as reached when the
/// package does not specify a larger approach radius.
const ARRIVAL_RADIUS: f32 = 16.0;

/// Retail human turning speed in degrees per second.
const TURN_SPEED_DEGREES_PER_SECOND: f32 = 90.0;

/// One actor's selected package, destination and active idle.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ActorAiState {
    /// Script package assigned by `AddScriptPackage`.
    pub(crate) script_package: Option<FormId>,

    /// Currently selected package.
    pub(crate) package: Option<FormId>,

    /// World-space destination from the selected package location.
    pub(crate) target: Option<Position>,

    /// Idle selected by the current package, when any.
    pub(crate) idle: Option<FormId>,

    /// Optional reference the actor is told to look at.
    pub(crate) look_target: Option<FormId>,

    /// Planned obstacle-aware route as feet positions.
    pub(crate) path: Vec<Position>,

    /// Index of the current waypoint in `path`.
    pub(crate) path_index: usize,
}

/// Session-owned AI package state keyed by actor reference.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct AiState {
    /// Actors with package, look or idle state.
    pub(crate) actors: BTreeMap<FormId, ActorAiState>,
}

/// One package form and its decoded record during selection.
struct PackageCandidate {
    /// Resolved package form.
    form: FormId,

    /// Decoded package record.
    package: Package,
}

impl Session {
    /// Applies one AI-related script action to the session package state.
    pub(crate) fn handle_ai_action(&mut self, action: &ScriptAction) {
        match action {
            ScriptAction::AddScriptPackage { actor, package } => {
                let actor = *actor;
                self.ai_state_mut(actor).script_package = Some(*package);
                self.select_actor_package(actor);
            }
            ScriptAction::RemoveScriptPackage { actor } => {
                let actor = *actor;
                self.ai_state_mut(actor).script_package = None;
                self.select_actor_package(actor);
            }
            ScriptAction::ResetAi { actor } => {
                self.select_actor_package(*actor);
            }
            ScriptAction::PlayIdle { actor, idle } => {
                if let Some(form) = self.resolve_idle_editor_id(idle) {
                    self.ai_state_mut(*actor).idle = Some(form);
                }
            }
            ScriptAction::LookAt { actor, target } => {
                self.ai_state_mut(*actor).look_target = Some(*target);
            }
            ScriptAction::StopLook { actor } => {
                self.ai_state_mut(*actor).look_target = None;
            }
            _ => {}
        }
    }

    /// Advances package travel, facing and active idles for one frame delta.
    pub(crate) fn update_ai_packages(&mut self, delta: Seconds) {
        let delta = delta.value();

        if !delta.is_finite() || delta <= 0.0 {
            self.apply_dialogue_facing();

            return;
        }

        let actors: Vec<FormId> = self.ai.actors.keys().copied().collect();

        for actor in actors {
            self.apply_look_target(actor, delta);
            self.move_package_actor(actor, delta);
            self.sync_actor_furniture(actor);
        }

        self.apply_dialogue_facing();
    }

    /// Assigns or clears an actor's furniture reference from its package target.
    fn sync_actor_furniture(&mut self, actor: FormId) {
        let target = self.active_furniture_target(actor);
        let desired = target.filter(|_| !self.actor_is_moving(actor));
        let current = self.script.current_furniture_ref(actor);

        if desired == current {
            return;
        }

        if desired.is_none()
            && !current.is_some_and(|reference| self.is_furniture_reference(reference))
        {
            return;
        }

        self.script.set_furniture_ref(actor, desired);
    }

    /// Returns the furniture reference targeted by an actor's active package.
    fn active_furniture_target(&self, actor: FormId) -> Option<FormId> {
        let package = self.active_actor_package(actor)?;
        let target = self.package_reference(package)?;

        self.with_world(|world| {
            let base = world.reference_base(target)?;

            world.furniture_by_form(base).map(|_| target)
        })
    }

    /// Returns whether a placed reference uses a furniture base record.
    fn is_furniture_reference(&self, reference: FormId) -> bool {
        self.with_world(|world| {
            world
                .reference_base(reference)
                .is_some_and(|base| world.furniture_by_form(base).is_some())
        })
    }

    /// Returns the currently selected package for an actor.
    #[must_use]
    pub fn active_actor_package(&self, actor: FormId) -> Option<FormId> {
        self.ai.actors.get(&actor).and_then(|state| state.package)
    }

    /// Returns the active idle form for an actor, when any.
    #[must_use]
    pub fn active_actor_idle(&self, actor: FormId) -> Option<FormId> {
        self.ai.actors.get(&actor).and_then(|state| state.idle)
    }

    /// Returns the animation model path of an actor's active idle.
    #[must_use]
    pub fn active_actor_idle_model(&self, actor: FormId) -> Option<String> {
        let idle = self.active_actor_idle(actor)?;

        self.with_world(|world| world.idle_by_form(idle).and_then(|idle| idle.model.clone()))
    }

    /// Returns whether the actor's active idle loops rather than plays once.
    #[must_use]
    pub fn active_actor_idle_looping(&self, actor: FormId) -> bool {
        let Some(idle) = self.active_actor_idle(actor) else {
            return true;
        };

        self.with_world(|world| {
            world
                .idle_by_form(idle)
                .map(|idle| !(idle.looping_min == 0 && idle.looping_max == 0))
        })
        .unwrap_or(true)
    }

    /// Returns whether an actor still has to travel to its package destination.
    #[must_use]
    pub fn actor_is_moving(&self, actor: FormId) -> bool {
        let Some(target) = self.actor_package_target(actor) else {
            return false;
        };
        let Some(transform) = self.actor_world_transform(actor) else {
            return false;
        };
        let dx = target.x - transform.position.x;
        let dy = target.y - transform.position.y;
        let radius = self.actor_arrival_radius(actor);

        dx * dx + dy * dy > radius * radius
    }

    /// Returns the approach radius for an actor's active package.
    pub(super) fn actor_arrival_radius(&self, actor: FormId) -> f32 {
        self.active_actor_package(actor)
            .and_then(|package| {
                self.with_world(|world| {
                    world
                        .package_by_form(package)
                        .map(|package| package.location.radius)
                })
            })
            .filter(|radius| *radius > 0)
            .map_or(ARRIVAL_RADIUS, |radius| radius as f32)
    }

    /// Returns an actor's effective reference transform including script and AI overrides.
    #[must_use]
    pub fn actor_world_transform(&self, actor: FormId) -> Option<Transform> {
        if let Some(transform) = self.script.reference_transform_override(actor) {
            return Some(transform);
        }

        self.with_world(|world| world.reference_transform(actor))
    }

    /// Returns the actor's current ground movement speed in game units per second.
    #[must_use]
    pub fn actor_move_speed(&self, actor: FormId) -> f32 {
        if let Some(character) = self.actor_characters.get(&actor) {
            return character.move_speed();
        }

        self.with_world(|world| walk_speed_for(world, 100.0))
    }

    /// Returns the actor's package destination, when one is active.
    #[must_use]
    pub fn actor_package_target(&self, actor: FormId) -> Option<Position> {
        self.ai.actors.get(&actor).and_then(|state| state.target)
    }

    /// Returns an actor's current look-at target, when set.
    #[must_use]
    pub fn actor_look_target(&self, actor: FormId) -> Option<FormId> {
        self.ai
            .actors
            .get(&actor)
            .and_then(|state| state.look_target)
    }

    /// Returns the route waypoints currently planned for an actor.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn actor_path(&self, actor: FormId) -> &[Position] {
        self.ai
            .actors
            .get(&actor)
            .map_or(&[], |state| state.path.as_slice())
    }

    /// Returns mutable AI state for one actor, creating an empty record.
    fn ai_state_mut(&mut self, actor: FormId) -> &mut ActorAiState {
        self.ai.actors.entry(actor).or_default()
    }

    /// Evaluates the actor's script and base package lists and selects the first pass.
    fn select_actor_package(&mut self, actor: FormId) {
        let script_package = self.ai.actors.get(&actor).and_then(|s| s.script_package);
        let candidates = self.package_candidates(actor, script_package);
        let selected = candidates
            .into_iter()
            .find(|candidate| self.package_passes(actor, &candidate.package));

        let Some(candidate) = selected else {
            let state = self.ai_state_mut(actor);
            state.package = None;
            state.target = None;
            state.idle = None;
            state.path.clear();
            state.path_index = 0;

            return;
        };
        let target = self.package_target(actor, &candidate.package);
        let state = self.ai_state_mut(actor);
        state.package = Some(candidate.form);
        state.target = target;
        state.idle = candidate.package.idles.first().copied();
        state.path.clear();
        state.path_index = 0;
    }

    /// Resolves one package's destination reference form.
    fn package_reference(&self, package: FormId) -> Option<FormId> {
        self.with_world(|world| {
            world
                .package_by_form(package)
                .and_then(|package| package.location.reference())
        })
    }

    /// Resolves a package's destination reference to its world position.
    fn package_target(&self, actor: FormId, package: &Package) -> Option<Position> {
        if actor == PLAYER_REFERENCE {
            return None;
        }

        package
            .location
            .reference()
            .and_then(|reference| self.actor_world_transform(reference))
            .map(|transform| transform.position)
    }

    /// Resolves the active package's destination reference heading, when present.
    pub(super) fn package_target_yaw(&self, actor: FormId) -> Option<f32> {
        let package = self.active_actor_package(actor)?;
        let reference = self.package_reference(package)?;

        self.with_world(|world| {
            world
                .reference_transform(reference)
                .map(|transform| transform.rotation.yaw)
        })
    }

    /// Collects candidate packages in priority order for one actor.
    fn package_candidates(
        &self,
        actor: FormId,
        script_package: Option<FormId>,
    ) -> Vec<PackageCandidate> {
        let actor_packages = if actor == PLAYER_REFERENCE {
            Vec::new()
        } else {
            self.with_world(|world| {
                let base = world
                    .reference_actor_base(actor)
                    .or_else(|| world.actor_base_by_form(actor).map(|_| actor));

                base.and_then(|base| world.actor_base_by_form(base))
                    .map(|base| base.packages.clone())
                    .unwrap_or_default()
            })
        };
        let mut forms = Vec::new();

        if let Some(package) = script_package {
            forms.push(package);
        }

        forms.extend(actor_packages);

        self.with_world(|world| {
            forms
                .into_iter()
                .filter_map(|form| {
                    world
                        .package_by_form(form)
                        .cloned()
                        .map(|package| PackageCandidate { form, package })
                })
                .collect()
        })
    }

    /// Evaluates every condition on one package for the actor.
    fn package_passes(&mut self, actor: FormId, package: &Package) -> bool {
        if package.conditions.is_empty() {
            return true;
        }

        let conditions: Vec<DialogueCondition> = package.conditions.clone();

        self.with_script_world(|script, world, view| {
            evaluate_conditions(script, world, view, &conditions, actor, PLAYER_REFERENCE)
        })
        .unwrap_or(false)
    }

    /// Resolves one idle editor ID to a loaded idle form.
    fn resolve_idle_editor_id(&self, editor_id: &str) -> Option<FormId> {
        self.with_world(|world| world.idle_form_by_editor_id(editor_id))
    }
}
