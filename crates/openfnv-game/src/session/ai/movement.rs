//! Walking actor controllers, package route following and furniture sync.

use std::collections::BTreeSet;

use openfnv_core::{FormId, PlanarDirection, Position, Seconds};
use openfnv_data::Transform;
use openfnv_physics::{Character, CharacterConfig};

use super::facing::turn_step;
use super::{PLAYER_REFERENCE, Session, path};
use crate::session::player::actor_character_config;

impl Session {
    /// Captures moving actor controllers before replacing the physics world.
    pub(crate) fn capture_actor_characters(&self) -> Vec<(FormId, CharacterConfig, Position)> {
        self.actor_characters
            .iter()
            .filter_map(|(actor, character)| {
                let center = self.physics.character_position(character)?;
                let feet = Position::new(center.x, center.y, center.z - character.center_height());

                Some((*actor, *character.config(), feet))
            })
            .collect()
    }

    /// Recreates moving actor controllers in a replacement physics world.
    pub(crate) fn restore_actor_characters(
        &mut self,
        saved: Vec<(FormId, CharacterConfig, Position)>,
    ) {
        let active: BTreeSet<FormId> = self
            .cell_actor_placements()
            .into_iter()
            .map(|(actor, _, _)| actor)
            .collect();
        self.actor_characters.clear();

        for (actor, config, feet) in saved {
            if !active.contains(&actor) {
                continue;
            }

            let character = self
                .physics
                .add_character(feet_at_center(feet, &config), config);
            self.actor_characters.insert(actor, character);
        }
    }

    /// Synchronizes actor character controllers with the active cell's actors.
    pub(crate) fn sync_actor_characters(&mut self) {
        let placements = self.cell_actor_placements();
        let active: BTreeSet<FormId> = placements.iter().map(|(actor, _, _)| *actor).collect();
        self.actor_characters
            .retain(|actor, _| active.contains(actor));

        let mut added = false;

        for (actor, feet, scale) in placements {
            if self.actor_characters.contains_key(&actor) {
                continue;
            }

            let config = self.actor_character_config(scale);
            let character = self
                .physics
                .add_character(feet_at_center(feet, &config), config);
            self.actor_characters.insert(actor, character);
            added = true;
        }

        if added {
            self.physics.refresh_queries();
        }
    }

    /// Builds actor capsule tuning using the retail walking speed.
    fn actor_character_config(&self, scale: f32) -> CharacterConfig {
        // TODO(#543): derive actor capsule extents from actor/race bounds
        // instead of the shared humanoid fallback.
        self.with_world(|world| {
            actor_character_config(world, CharacterConfig::fallback_half_extents(), scale)
        })
    }

    /// Returns the active cell's enabled actor references and scales.
    fn cell_actor_placements(&self) -> Vec<(FormId, Position, f32)> {
        let cell = self.cell;

        self.with_world(|world| {
            let Some(cell_data) = world.cell(cell) else {
                return Vec::new();
            };
            let mut placements = Vec::new();

            for handle in cell_data.references() {
                let Some(reference) = world.reference(*handle) else {
                    continue;
                };
                let Some(form) = world.form_data(reference.form()) else {
                    continue;
                };
                let actor = form.id();

                if actor == PLAYER_REFERENCE
                    || !world.reference_enabled(*handle)
                    || !world.reference_is_actor(actor)
                {
                    continue;
                }

                let transform = self
                    .script
                    .reference_transform_override(actor)
                    .or_else(|| world.reference_transform(actor));

                if let Some(transform) = transform {
                    placements.push((actor, transform.position, reference.data().scale));
                }
            }

            placements
        })
    }

    /// Creates or retrieves the moving character controller for one actor.
    fn take_actor_character(&mut self, actor: FormId, feet: Position) -> Character {
        if let Some(character) = self.actor_characters.remove(&actor) {
            return character;
        }

        let scale = self.with_world(|world| {
            world
                .form(actor)
                .and_then(|handle| world.reference_by_form(handle))
                .and_then(|handle| world.reference(handle))
                .map_or(1.0, |reference| reference.data().scale)
        });
        let config = self.actor_character_config(scale);

        self.physics
            .add_character(feet_at_center(feet, &config), config)
    }

    /// Ensures the actor has a navigation route for its current target.
    fn ensure_actor_path(&mut self, actor: FormId, character: &Character, target: Position) {
        let needs_plan = self
            .ai
            .actors
            .get(&actor)
            .is_none_or(|state| state.path.is_empty() || state.target != Some(target));

        if !needs_plan {
            return;
        }

        let Some(character_center) = self.physics.character_position(character) else {
            return;
        };
        let route = path::plan_path(&self.physics, character, character_center, target);

        if let Some(state) = self.ai.actors.get_mut(&actor) {
            state.path = route;
            state.path_index = 0;
        }
    }

    /// Turns a stationary package actor toward its arrival heading.
    fn turn_to_package_arrival(&mut self, actor: FormId, transform: Transform, delta: f32) {
        if self.actor_look_target(actor).is_some() {
            return;
        }

        if let Some(desired) = self.package_target_yaw(actor) {
            self.turn_actor_yaw_toward(actor, transform, desired, turn_step(delta));
        }
    }

    /// Moves one actor toward its package destination using collision and path following.
    pub(super) fn move_package_actor(&mut self, actor: FormId, delta: f32) {
        let (Some(target), Some(transform)) = (
            self.ai.actors.get(&actor).and_then(|state| state.target),
            self.actor_world_transform(actor),
        ) else {
            return;
        };
        let current_furniture = self.script.current_furniture_ref(actor);

        if current_furniture.is_some() && current_furniture == self.active_furniture_target(actor) {
            self.turn_to_package_arrival(actor, transform, delta);

            return;
        }

        let dx_target = target.x - transform.position.x;
        let dy_target = target.y - transform.position.y;
        let arrival_radius = self.actor_arrival_radius(actor);

        if dx_target.hypot(dy_target) <= arrival_radius {
            self.turn_to_package_arrival(actor, transform, delta);

            return;
        }

        let mut character = self.take_actor_character(actor, transform.position);
        self.ensure_actor_path(actor, &character, target);
        self.advance_package_actor(actor, &mut character, transform, target, delta);
        self.actor_characters.insert(actor, character);
    }

    /// Advances one actor along its current route waypoint and updates its heading.
    fn advance_package_actor(
        &mut self,
        actor: FormId,
        character: &mut Character,
        mut transform: Transform,
        target: Position,
        delta: f32,
    ) {
        let Some((dx, dy, distance)) =
            self.current_waypoint_offset(actor, transform.position, target)
        else {
            return;
        };

        if distance <= f32::EPSILON {
            return;
        }

        let direction = PlanarDirection::new(dx / distance, dy / distance);

        self.physics.ground_character(character);

        let state =
            self.physics
                .move_character(character, direction, false, 1.0, Seconds::new(delta));

        transform.position = Position::new(
            state.position.x,
            state.position.y,
            state.position.z - character.center_height(),
        );
        self.turn_actor_toward(actor, transform, dx, dy, turn_step(delta));
    }

    /// Returns the planar offset and distance to the next route waypoint.
    fn current_waypoint_offset(
        &mut self,
        actor: FormId,
        position: Position,
        target: Position,
    ) -> Option<(f32, f32, f32)> {
        let mut waypoint = self
            .ai
            .actors
            .get(&actor)
            .and_then(|state| state.path.get(state.path_index).copied())
            .unwrap_or(target);
        let mut dx = waypoint.x - position.x;
        let mut dy = waypoint.y - position.y;
        let mut distance = dx.hypot(dy);

        if distance <= waypoint_radius()
            && let Some(state) = self.ai.actors.get_mut(&actor)
            && state.path_index + 1 < state.path.len()
        {
            state.path_index += 1;
            waypoint = state.path[state.path_index];
            dx = waypoint.x - position.x;
            dy = waypoint.y - position.y;
            distance = dx.hypot(dy);
        }

        Some((dx, dy, distance))
    }
}

/// Converts feet and tuning into a capsule centre.
fn feet_at_center(feet: Position, config: &CharacterConfig) -> Position {
    Position::new(feet.x, feet.y, feet.z + config.center_height())
}

/// Distance at which one navigation waypoint counts as reached.
// TODO(#545): replace the provisional waypoint tolerance with retail path-following data.
fn waypoint_radius() -> f32 {
    12.0
}
