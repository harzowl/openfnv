//! Crosshair target selection and activation.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    CellOverlay, CharacterCollider, ContainerOverlay, CrosshairState, FirstPersonCamera,
    GamePhysics,
};

use crate::containers::{ContainerEntity, InventoryItem, InventoryKind, PlayerInventory};
use crate::doors::{DoorActivation, DoorEntity};
use crate::pickup::{PickedUpItems, WorldItem};
use crate::player::Player;
use crate::raycast::{InteractionBounds, first_person_view, ray_bounds};

/// `fActivatePickLength` documented default, in game units.
const INTERACT_RANGE: f32 = 180.0;

/// `fActivatePickSphereRadius` shipped default, in game units.
const INTERACT_PADDING: f32 = 16.0;

/// Distance margin that keeps a target's own collision from blocking the pick.
/// The interaction box is padded beyond the model bounds by
/// [`INTERACT_PADDING`], so the target's collider sits behind the box entry.
/// The margin absorbs collider and float differences at the boundary.
const OCCLUSION_MARGIN: f32 = 1.0;

/// An interactable object under the center ray.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Interactable {
    /// A lootable container.
    Container {
        /// The container anchor.
        entity: Entity,
    },

    /// A load door.
    Door {
        /// The door anchor.
        entity: Entity,
    },

    /// A loose world item.
    Pickup {
        /// The pickup anchor.
        entity: Entity,
    },
}

/// The interaction currently under the center ray.
#[derive(Debug, Default, Resource)]
pub(crate) struct InteractionTarget {
    target: Option<Interactable>,
}

impl InteractionTarget {
    /// Returns the active anchor entity.
    pub(crate) fn entity(&self) -> Option<Entity> {
        match self.target {
            Some(
                Interactable::Container { entity }
                | Interactable::Door { entity }
                | Interactable::Pickup { entity },
            ) => Some(entity),
            None => None,
        }
    }
}

/// Read-only world queries used to pick the crosshair target.
#[derive(SystemParam)]
pub(crate) struct CrosshairWorld<'w, 's> {
    /// The active first-person camera.
    cameras: Query<'w, 's, &'static GlobalTransform, With<FirstPersonCamera>>,

    /// The local player.
    players: Query<'w, 's, &'static Player>,

    /// Static world used for occlusion.
    physics: Res<'w, GamePhysics>,

    /// Lootable containers.
    containers: Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalTransform,
            &'static ContainerEntity,
            &'static InteractionBounds,
        ),
    >,

    /// Load doors.
    doors: Query<
        'w,
        's,
        (Entity, &'static GlobalTransform, &'static InteractionBounds),
        With<DoorEntity>,
    >,

    /// Loose world items.
    items: Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalTransform,
            &'static WorldItem,
            &'static InteractionBounds,
        ),
    >,
}

/// Mutable state used to activate the current target.
#[derive(SystemParam)]
pub(crate) struct InteractionWorld<'w, 's> {
    /// Keyboard state.
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,

    /// The current crosshair target.
    target: Res<'w, InteractionTarget>,

    /// Lootable containers.
    containers: Query<'w, 's, &'static mut ContainerEntity>,

    /// Load doors.
    doors: Query<'w, 's, &'static DoorEntity>,

    /// Loose world items.
    items: Query<'w, 's, &'static WorldItem>,

    /// The player inventory.
    inventory: ResMut<'w, PlayerInventory>,

    /// World item references already taken.
    picked_up: ResMut<'w, PickedUpItems>,

    /// Static collision world.
    physics: ResMut<'w, GamePhysics>,

    /// The debug overlay.
    overlay: Option<ResMut<'w, CellOverlay>>,

    /// Door activation requests.
    activations: MessageWriter<'w, DoorActivation>,
}

/// Activates the ray target when `E` is pressed.
pub(crate) fn interact(mut world: InteractionWorld, mut commands: Commands) {
    let Some(keys) = world.keys.as_deref() else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    match world.target.target {
        Some(Interactable::Container { entity }) => {
            loot_container(entity, &mut world);
        }
        Some(Interactable::Door { entity }) => {
            activate_door(entity, &mut world);
        }
        Some(Interactable::Pickup { entity }) => {
            take_item(entity, &mut world, &mut commands);
        }
        None => {}
    }
}

/// Moves one container's contents into the player inventory.
fn loot_container(entity: Entity, world: &mut InteractionWorld<'_, '_>) {
    let Ok(mut container) = world.containers.get_mut(entity) else {
        return;
    };

    let items = std::mem::take(&mut container.items);
    let total: i32 = items.iter().map(|item| item.count).sum();
    let label = container.label.clone();
    container.looted = true;

    for item in items {
        world.inventory.add(item);
    }

    if let Some(overlay) = world.overlay.as_mut() {
        overlay.loot = Some(if total == 0 {
            format!("{label} is empty")
        } else {
            format!("Looted {total} from {label}")
        });
    }

    info!(container = %label, total, "container looted");
}

/// Requests the transition through one door.
fn activate_door(entity: Entity, world: &mut InteractionWorld<'_, '_>) {
    let Ok(door) = world.doors.get(entity) else {
        return;
    };

    world.activations.write(DoorActivation {
        reference: door.reference,
        label: door.label.clone(),
        teleport: door.teleport,
    });
}

/// Takes one loose item, removing its mesh and collision.
fn take_item(entity: Entity, world: &mut InteractionWorld<'_, '_>, commands: &mut Commands) {
    let Ok(item) = world.items.get(entity) else {
        return;
    };
    let item = item.clone();

    world.picked_up.insert(item.reference);
    world.inventory.add(InventoryItem {
        item: item.item,
        label: item.label.clone(),
        count: 1,
        kind: InventoryKind::Other,
        weight: item.weight,
    });
    world.physics.remove_colliders(&item.colliders);

    for root in item.roots {
        commands.entity(root).despawn();
    }

    commands.entity(entity).despawn();

    if let Some(overlay) = world.overlay.as_mut() {
        overlay.loot = Some(format!("Picked up {}", item.label));
    }

    info!(item = %item.label, "world item picked up");
}

/// Raycasts from the camera and updates the interaction crosshair.
pub(crate) fn update_crosshair(
    mut crosshair: Option<ResMut<CrosshairState>>,
    mut target: ResMut<InteractionTarget>,
    mut contents: Option<ResMut<ContainerOverlay>>,
    world: CrosshairWorld,
) {
    let Some(crosshair) = crosshair.as_mut() else {
        return;
    };

    target.target = None;
    crosshair.interactable = false;

    let Some((origin, direction, exclude)) = first_person_view(&world.cameras, &world.players)
    else {
        return;
    };
    let ray = PickRay {
        origin,
        direction,
        physics: &world.physics,
        exclude,
    };

    let nearest = nearest_interactable(&world.containers, &world.doors, &world.items, &ray);
    let interactable = nearest.map(|(interactable, _)| interactable);

    if let Some(interactable) = interactable {
        target.target = Some(interactable);
        crosshair.interactable = true;
    }

    update_container_overlay(contents.as_deref_mut(), interactable, &world.containers);
}

/// Shows the container contents only while a container is the crosshair target.
fn update_container_overlay(
    overlay: Option<&mut ContainerOverlay>,
    target: Option<Interactable>,
    containers: &Query<(
        Entity,
        &GlobalTransform,
        &ContainerEntity,
        &InteractionBounds,
    )>,
) {
    let Some(overlay) = overlay else {
        return;
    };

    overlay.visible = false;
    overlay.lines.clear();

    let Some(Interactable::Container { entity }) = target else {
        return;
    };
    let Ok((_, _, container, _)) = containers.get(entity) else {
        return;
    };

    overlay.visible = true;
    overlay.lines = container_lines(container);
}

/// Returns the lines shown for one container.
fn container_lines(container: &ContainerEntity) -> Vec<String> {
    let mut lines = vec![container.label.clone()];

    if container.items.is_empty() {
        lines.push("[Empty]".to_string());

        return lines;
    }

    lines.extend(
        container
            .items
            .iter()
            .map(|item| format!("{} x{}", item.label, item.count)),
    );

    lines
}

/// Returns the nearest interaction candidate that is both in range and visible.
fn nearest_interactable(
    containers: &Query<(
        Entity,
        &GlobalTransform,
        &ContainerEntity,
        &InteractionBounds,
    )>,
    doors: &Query<(Entity, &GlobalTransform, &InteractionBounds), With<DoorEntity>>,
    items: &Query<(Entity, &GlobalTransform, &WorldItem, &InteractionBounds)>,
    ray: &PickRay<'_>,
) -> Option<(Interactable, f32)> {
    let mut nearest = None;

    for (entity, transform, _container, bounds) in containers {
        consider_hit(
            &mut nearest,
            Interactable::Container { entity },
            transform,
            bounds,
            ray,
        );
    }

    for (entity, transform, bounds) in doors {
        consider_hit(
            &mut nearest,
            Interactable::Door { entity },
            transform,
            bounds,
            ray,
        );
    }

    for (entity, transform, _, bounds) in items {
        consider_hit(
            &mut nearest,
            Interactable::Pickup { entity },
            transform,
            bounds,
            ray,
        );
    }

    nearest
}

/// The view ray and world state shared by every interaction candidate.
struct PickRay<'a> {
    /// Camera position.
    origin: Vec3,

    /// Camera forward direction.
    direction: Vec3,

    /// Static world used for occlusion.
    physics: &'a GamePhysics,

    /// The player's own collider, skipped by world casts.
    exclude: Option<CharacterCollider>,
}

/// Keeps the nearest unoccluded interaction-box hit within range.
fn consider_hit(
    nearest: &mut Option<(Interactable, f32)>,
    interactable: Interactable,
    transform: &GlobalTransform,
    bounds: &InteractionBounds,
    ray: &PickRay<'_>,
) {
    let Some(distance) = ray_bounds(
        ray.origin,
        ray.direction,
        INTERACT_RANGE,
        transform,
        bounds,
        INTERACT_PADDING,
    ) else {
        return;
    };

    if is_occluded(
        ray.origin,
        ray.direction,
        distance,
        ray.physics,
        ray.exclude,
    ) {
        return;
    }

    if nearest.is_none_or(|(_, best)| distance < best) {
        *nearest = Some((interactable, distance));
    }
}

/// Returns whether static world geometry blocks the ray before the box.
fn is_occluded(
    origin: Vec3,
    direction: Vec3,
    distance: f32,
    physics: &GamePhysics,
    exclude: Option<CharacterCollider>,
) -> bool {
    let limit = distance - OCCLUSION_MARGIN;

    if limit <= 0.0 {
        return false;
    }

    physics
        .cast_ray(origin, direction, limit, exclude)
        .is_some()
}

#[cfg(test)]
mod tests;
