//! AI package selection, travel movement and active idle presentation.

use std::collections::BTreeMap;

use openfnv_core::{FormId, Position, Radians, Seconds};
use openfnv_data::{DialogueCondition, Package, Rotation, Transform};
use openfnv_obscript::ScriptAction;

use super::Session;
use super::conditions::evaluate_conditions;

/// Player reference form used by package conditions.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Distance at which a package destination counts as reached.
const ARRIVAL_RADIUS: f32 = 16.0;

/// Provisional walking speed for package travel, in game units per second.
// TODO(#415): derive package locomotion speed from the actor and package.
const PACKAGE_WALK_SPEED: f32 = 120.0;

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

    /// Advances package travel movement for all actors by one frame delta.
    pub(crate) fn update_ai_packages(&mut self, delta: Seconds) {
        let delta = delta.value();

        if !delta.is_finite() || delta <= 0.0 {
            return;
        }

        let actors: Vec<FormId> = self.ai.actors.keys().copied().collect();

        for actor in actors {
            self.apply_look_target(actor);
            self.move_package_actor(actor, delta);
            self.sync_actor_furniture(actor);
        }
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

        self.with_world(|world| {
            let target = world
                .package_by_form(package)
                .and_then(|package| package.location.reference())?;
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

    /// Turns an actor toward its look-at reference, when one is set.
    fn apply_look_target(&mut self, actor: FormId) {
        let Some(target) = self.actor_look_target(actor) else {
            return;
        };
        let (Some(transform), Some(target)) = (
            self.actor_world_transform(actor),
            self.actor_world_transform(target),
        ) else {
            return;
        };
        let dx = target.position.x - transform.position.x;
        let dy = target.position.y - transform.position.y;

        if dx * dx + dy * dy > f32::EPSILON {
            self.turn_actor(actor, transform, dx, dy);
        }
    }

    /// Sets an actor's yaw toward a planar direction and saves the override.
    fn turn_actor(&mut self, actor: FormId, mut transform: Transform, dx: f32, dy: f32) {
        let yaw = (-dx).atan2(dy);
        transform.rotation = Rotation::new(
            Radians::new(0.0),
            Radians::new(transform.rotation.roll),
            Radians::new(yaw),
        );
        self.script
            .set_reference_transform_override(actor, transform);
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

        dx * dx + dy * dy > ARRIVAL_RADIUS * ARRIVAL_RADIUS
    }

    /// Returns an actor's effective reference transform including script and AI overrides.
    #[must_use]
    pub fn actor_world_transform(&self, actor: FormId) -> Option<Transform> {
        if let Some(transform) = self.script.reference_transform_override(actor) {
            return Some(transform);
        }

        self.with_world(|world| world.reference_transform(actor))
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

            return;
        };
        let target = self.package_target(actor, &candidate.package);
        let state = self.ai_state_mut(actor);
        state.package = Some(candidate.form);
        state.target = target;
        state.idle = candidate.package.idles.first().copied();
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

    /// Moves one actor toward its package destination.
    fn move_package_actor(&mut self, actor: FormId, delta: f32) {
        let (Some(target), Some(mut transform)) = (
            self.ai.actors.get(&actor).and_then(|state| state.target),
            self.actor_world_transform(actor),
        ) else {
            return;
        };
        let dx = target.x - transform.position.x;
        let dy = target.y - transform.position.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance <= ARRIVAL_RADIUS {
            return;
        }

        let step = (PACKAGE_WALK_SPEED * delta).min(distance);
        let scale = step / distance;

        transform.position = Position::new(
            transform.position.x + dx * scale,
            transform.position.y + dy * scale,
            transform.position.z,
        );
        self.turn_actor(actor, transform, dx, dy);
    }
}
