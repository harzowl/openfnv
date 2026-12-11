//! Hostile actor state and spawn geometry.

use bevy::prelude::*;
use openfnv_engine::{GamePhysics, to_bevy};
use openfnv_formats::FormId;
use openfnv_formats::esm::{Creature, Plugin as EsmPlugin, Record, Signature};
use openfnv_formats::nif::Vector3 as NifVector3;
use tracing::warn;

use crate::actors::ActorSnapshot;
use crate::cell::ModelSpawner;
use crate::movement::MovementConfig;

/// Documented default `ACBS` speed multiplier.
const DEFAULT_SPEED_MULTIPLIER: u16 = 100;

/// Lift above the current floor used to start the ground probe.
const GROUND_PROBE_LIFT: f32 = 16.0;

/// Maximum drop that still counts as the floor below an actor.
const GROUND_PROBE_DISTANCE: f32 = 128.0;

/// A hostile creature actor.
#[derive(Debug, Component)]
pub struct HostileActor {
    /// The placed reference FormID, or `None` for a debug spawn.
    pub(super) reference: Option<FormId>,

    /// Display name.
    pub(super) name: String,

    /// Remaining health.
    pub(super) health: f32,

    /// Maximum health.
    pub(super) max_health: f32,

    /// Damage per melee hit.
    pub(super) damage: f32,

    /// Damage threshold.
    pub(super) damage_threshold: f32,

    /// Damage resistance as a fraction.
    pub(super) damage_resistance: f32,

    /// Distance at which the next melee hit lands.
    pub(super) attack_reach: f32,

    /// Pursuit speed in game units per second.
    pub(super) speed: f32,

    /// Seconds until the next melee hit.
    pub(super) attack_cooldown: f32,

    /// Hit-sphere centre in the actor's local space.
    pub(super) hit_center: Vec3,

    /// Hit-sphere radius before the actor scale.
    pub(super) hit_radius: f32,

    /// Whether the actor has died.
    pub(super) dead: bool,
}

impl HostileActor {
    /// Captures this actor's state for a save.
    #[must_use]
    pub fn snapshot(&self, transform: &Transform) -> Option<ActorSnapshot> {
        let reference = self.reference?;
        let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);

        Some(ActorSnapshot {
            reference,
            position: transform.translation,
            yaw,
            health: self.health,
            max_health: self.max_health,
            dead: self.dead,
        })
    }
}

/// Finds one creature by editor ID.
pub(super) fn find_creature(plugin: &EsmPlugin, editor_id: &str) -> Option<Creature> {
    for info in plugin.records() {
        if info.signature != Signature::CREA {
            continue;
        }

        let Ok(Some(Record::Creature { creature })) = plugin.record(info.form_id) else {
            continue;
        };

        if creature.editor_id.as_deref() == Some(editor_id) {
            return Some(creature);
        }
    }

    None
}

/// Returns the actor components and base scale for a creature.
fn actor_state(
    creature: &Creature,
    movement: &MovementConfig,
    reference: Option<FormId>,
) -> Option<(HostileActor, f32)> {
    let scale = creature.base_scale.unwrap_or(1.0);
    let (hit_center, hit_radius) = hit_shape(creature)?;
    let speed_multiplier = creature
        .speed_multiplier
        .unwrap_or(DEFAULT_SPEED_MULTIPLIER);
    let speed =
        movement.walk_speed * f32::from(speed_multiplier) / f32::from(DEFAULT_SPEED_MULTIPLIER);
    let name = creature
        .full_name
        .as_ref()
        .or(creature.editor_id.as_ref())
        .map_or_else(|| "Gecko".to_string(), |name| name.as_str().to_string());
    let actor = HostileActor {
        reference,
        name,
        health: f32::from(creature.health),
        max_health: f32::from(creature.health),
        damage: f32::from(creature.damage),
        damage_threshold: 0.0,
        damage_resistance: 0.0,
        attack_reach: f32::from(creature.attack_reach.unwrap_or(0)),
        speed,
        attack_cooldown: 0.0,
        hit_center,
        hit_radius,
        dead: false,
    };

    Some((actor, scale))
}

/// Spawns the actor entity and its models.
pub(super) fn spawn_actor(
    commands: &mut Commands,
    spawner: &mut ModelSpawner,
    creature: &Creature,
    movement: &MovementConfig,
    ground: Vec3,
    yaw: f32,
) -> Option<String> {
    let (actor, scale) = actor_state(creature, movement, None)?;
    let actor_name = actor.name.clone();
    let transform = Transform {
        translation: ground,
        rotation: Quat::from_rotation_y(yaw),
        scale: Vec3::splat(scale),
    };
    let entity = commands
        .spawn((actor, transform, Visibility::Inherited))
        .id();
    spawn_models(commands, spawner, creature, entity);

    Some(actor_name)
}

/// Attaches combat state and models to a placed reference anchor.
pub(super) fn attach_actor(
    commands: &mut Commands,
    spawner: &mut ModelSpawner,
    creature: &Creature,
    movement: &MovementConfig,
    entity: Entity,
    reference: FormId,
    transform: &mut Transform,
) -> bool {
    let Some((actor, scale)) = actor_state(creature, movement, Some(reference)) else {
        return false;
    };

    transform.scale *= Vec3::splat(scale);
    commands
        .entity(entity)
        .insert((actor, Visibility::Inherited));
    spawn_models(commands, spawner, creature, entity);

    true
}

/// Spawns one creature's model parts under an actor entity.
fn spawn_models(
    commands: &mut Commands,
    spawner: &mut ModelSpawner,
    creature: &Creature,
    entity: Entity,
) {
    for path in creature_models(creature) {
        if !spawner.spawn(commands, &path, entity) {
            warn!(model = %path, "gecko model could not be spawned");
        }
    }
}

/// Returns the local hit sphere for a creature.
fn hit_shape(creature: &Creature) -> Option<(Vec3, f32)> {
    let bounds = creature.object_bounds?;
    let size = bounds.size();

    if size.x <= 0.0 || size.y <= 0.0 || size.z <= 0.0 {
        return None;
    }

    let centre = NifVector3::new(
        (bounds.min.x + bounds.max.x) * 0.5,
        (bounds.min.y + bounds.max.y) * 0.5,
        (bounds.min.z + bounds.max.z) * 0.5,
    );
    let half = Vec3::new(size.x, size.y, size.z) * 0.5;

    Some((to_bevy(centre), half.length()))
}

/// Resolves the `NIFZ` parts, or the base model when the list is empty.
fn creature_models(creature: &Creature) -> Vec<String> {
    let Some(base) = creature.model.as_ref().map(|model| model.as_str()) else {
        return Vec::new();
    };
    let directory = base.rsplit_once('\\').map(|(directory, _)| directory);

    if creature.models.is_empty() {
        return vec![base.to_string()];
    }

    creature
        .models
        .iter()
        .map(|part| {
            let part = part.as_str();

            if part.contains('\\') {
                part.to_string()
            } else if let Some(directory) = directory {
                format!("{directory}\\{part}")
            } else {
                part.to_string()
            }
        })
        .collect()
}

/// Returns the ground point under a position, or the position itself.
pub(super) fn ground_height(physics: &GamePhysics, point: Vec3) -> Vec3 {
    let origin = point + Vec3::Y * GROUND_PROBE_LIFT;
    let Some(hit) = physics.cast_ray(origin, Vec3::NEG_Y, GROUND_PROBE_DISTANCE, None) else {
        return point;
    };

    origin + Vec3::NEG_Y * hit
}

/// Turns an actor toward a horizontal direction.
pub(super) fn face(transform: &mut Transform, direction: Vec3) {
    if direction.length_squared() > 0.0 {
        transform.rotation = Quat::from_rotation_y((-direction.x).atan2(-direction.z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_formats::FormId;
    use openfnv_formats::esm::{GameString, ObjectBounds, Vector3};

    /// Builds a minimal creature with the supplied model data.
    fn creature(model: Option<&str>, models: &[&str]) -> Creature {
        Creature {
            model: model.map(|value| GameString::from_bytes(value.as_bytes())),
            full_name: None,
            models: models
                .iter()
                .map(|value| GameString::from_bytes(value.as_bytes()))
                .collect(),
            form_id: FormId::from_raw(1),
            editor_id: None,
            object_bounds: None,
            health: 0,
            damage: 0,
            attack_reach: None,
            speed_multiplier: None,
            base_scale: None,
        }
    }

    #[test]
    fn nifz_parts_resolve_next_to_the_base_model() {
        let parts = creature(Some("creatures\\NVGecko\\skeleton.nif"), &["NVGecko.NIF"]);

        assert_eq!(
            creature_models(&parts),
            vec!["creatures\\NVGecko\\NVGecko.NIF".to_string()]
        );
    }

    #[test]
    fn object_bounds_become_a_centred_hit_sphere() {
        let mut gecko = creature(None, &[]);
        gecko.object_bounds = Some(ObjectBounds {
            min: Vector3 {
                x: -30.0,
                y: -70.0,
                z: 0.0,
            },
            max: Vector3 {
                x: 30.0,
                y: 70.0,
                z: 100.0,
            },
        });

        let (centre, radius) = hit_shape(&gecko).expect("bounds produce a hit sphere");

        assert_eq!(centre, Vec3::new(0.0, 50.0, 0.0));
        assert!((radius - Vec3::new(30.0, 70.0, 50.0).length()).abs() < 0.01);
    }

    #[test]
    fn facing_uses_the_bevy_negative_z_forward_axis() {
        let mut transform = Transform::IDENTITY;

        face(&mut transform, Vec3::NEG_Z);
        assert!(transform.rotation.angle_between(Quat::IDENTITY) < 0.01);

        face(&mut transform, Vec3::Z);

        let expected = Quat::from_rotation_y(std::f32::consts::PI);
        assert!(transform.rotation.angle_between(expected) < 0.01);
    }
}
