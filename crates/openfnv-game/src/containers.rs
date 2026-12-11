//! Containers, the player inventory and the first loot interaction.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_engine::{
    CellOverlay, CharacterCollider, CrosshairState, FirstPersonCamera, GamePhysics,
};
use openfnv_formats::FormId;

use crate::doors::{DoorActivation, DoorEntity};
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

/// Game hours a detached cell keeps its container contents.
///
/// Documented default 72. Read `iHoursToRespawnCell` instead in #348.
const RESPAWN_HOURS: f64 = 72.0;

/// Saved container state for one detached reference.
#[derive(Debug, Clone, PartialEq)]
pub struct DetachedContainer {
    /// The reference FormID.
    pub reference: FormId,

    /// Remaining item stacks.
    pub items: Vec<InventoryItem>,

    /// Whether it was emptied.
    pub looted: bool,

    /// Game hour when the owning cell detached.
    pub detached_at: f64,

    /// Whether the owning zone vetoes resets.
    pub never_reset: bool,
}

/// TEMPORARY: debug switches for reset testing. Remove with #118.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct DebugResetSettings {
    /// Treat every cell as a never-reset zone.
    pub force_never_reset: bool,
}

/// An interactable object under the center ray.
#[derive(Debug, Clone, Copy)]
enum Interactable {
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
}

/// The interaction currently under the center ray.
#[derive(Debug, Default, Resource)]
struct InteractionTarget {
    target: Option<Interactable>,
}

/// Container state that survives cell unload.
#[derive(Resource, Default)]
pub struct ContainerResetState {
    saved: BTreeMap<FormId, DetachedContainer>,
}

impl ContainerResetState {
    /// Saves one container at cell detach time.
    pub fn save(
        &mut self,
        reference: FormId,
        items: Vec<InventoryItem>,
        looted: bool,
        detached_at: f64,
        never_reset: bool,
    ) {
        self.saved.insert(
            reference,
            DetachedContainer {
                reference,
                items,
                looted,
                detached_at,
                never_reset,
            },
        );
    }

    /// Takes one saved container, returning it only before the reset interval.
    fn take(&mut self, reference: FormId, now: f64) -> Option<DetachedContainer> {
        let saved = self.saved.remove(&reference)?;

        (saved.never_reset || now - saved.detached_at < RESPAWN_HOURS).then_some(saved)
    }

    /// Returns every detached container for a save.
    #[must_use]
    pub fn snapshot(&self) -> Vec<DetachedContainer> {
        self.saved.values().cloned().collect()
    }

    /// Replaces every detached container from a save.
    pub fn restore(&mut self, containers: Vec<DetachedContainer>) {
        self.saved = containers
            .into_iter()
            .map(|container| (container.reference, container))
            .collect();
    }
}

/// What the player can do with one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventoryKind {
    /// A weapon.
    Weapon,

    /// Apparel.
    Apparel,

    /// An aid item.
    Aid,

    /// Anything else.
    Other,
}

/// One item stack in the player inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryItem {
    /// The item base FormID.
    pub item: FormId,

    /// The display label from the base record.
    pub label: String,

    /// The stack count.
    pub count: i32,

    /// What the item is used for.
    pub kind: InventoryKind,
}

/// Items the player currently carries.
#[derive(Debug, Default, Resource)]
pub struct PlayerInventory {
    items: BTreeMap<FormId, InventoryItem>,
}

impl PlayerInventory {
    /// Returns a stable snapshot of every stack.
    #[must_use]
    pub fn snapshot(&self) -> Vec<InventoryItem> {
        self.items.values().cloned().collect()
    }

    /// Replaces every stack with a saved snapshot.
    pub fn restore(&mut self, items: Vec<InventoryItem>) {
        self.items = items.into_iter().map(|item| (item.item, item)).collect();
    }

    /// Adds a stack, merging by item FormID.
    pub fn add(&mut self, item: InventoryItem) {
        if let Some(existing) = self.items.get_mut(&item.item) {
            existing.count += item.count;
        } else {
            self.items.insert(item.item, item);
        }
    }

    /// Returns the total item count.
    #[must_use]
    pub fn total(&self) -> i32 {
        self.items.values().map(|item| item.count).sum()
    }

    /// Returns the distinct item stacks.
    pub fn stacks(&self) -> impl Iterator<Item = &InventoryItem> {
        self.items.values()
    }

    /// Returns the item at one display index.
    #[must_use]
    pub fn nth(&self, index: usize) -> Option<&InventoryItem> {
        self.items.values().nth(index)
    }

    /// Consumes one unit of an item.
    pub fn consume_one(&mut self, item: FormId) {
        let Some(stack) = self.items.get_mut(&item) else {
            return;
        };

        stack.count -= 1;

        if stack.count <= 0 {
            self.items.remove(&item);
        }
    }
}

/// A lootable container anchored at a reference.
#[derive(Debug, Clone, Component)]
pub struct ContainerEntity {
    /// The reference FormID.
    pub reference: FormId,

    /// The display label.
    pub label: String,

    /// The items still inside.
    pub items: Vec<InventoryItem>,

    /// Whether the player has emptied it.
    pub looted: bool,
}

/// Registers the loot interaction and the inventory overlay sync.
pub struct ContainerPlugin;

impl Plugin for ContainerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInventory>()
            .init_resource::<ContainerResetState>()
            .init_resource::<DebugResetSettings>()
            .init_resource::<InteractionTarget>()
            .add_message::<DoorActivation>()
            .add_systems(
                Update,
                (update_crosshair, interact, restore_containers, sync_overlay).chain(),
            );
    }
}

/// Activates the ray target when `E` is pressed.
fn interact(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    target: Res<InteractionTarget>,
    mut inventory: ResMut<PlayerInventory>,
    mut overlay: Option<ResMut<CellOverlay>>,
    mut containers: Query<&mut ContainerEntity>,
    doors: Query<&DoorEntity>,
    mut activations: MessageWriter<DoorActivation>,
) {
    let Some(keys) = keys else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    match target.target {
        Some(Interactable::Container { entity }) => {
            let Ok(mut container) = containers.get_mut(entity) else {
                return;
            };

            let items = std::mem::take(&mut container.items);
            let total: i32 = items.iter().map(|item| item.count).sum();
            let label = container.label.clone();
            container.looted = true;

            for item in items {
                inventory.add(item);
            }

            if let Some(overlay) = overlay.as_mut() {
                overlay.loot = Some(format!("Looted {total} from {label}"));
            }

            info!(container = %label, total, "container looted");
        }
        Some(Interactable::Door { entity }) => {
            let Ok(door) = doors.get(entity) else {
                return;
            };

            activations.write(DoorActivation {
                reference: door.reference,
                label: door.label.clone(),
                teleport: door.teleport,
            });
        }
        None => {}
    }
}

/// Restores container contents saved when their cell detached.
fn restore_containers(
    mut reset: ResMut<ContainerResetState>,
    weather: Res<openfnv_engine::SkyWeather>,
    mut containers: Query<&mut ContainerEntity, Added<ContainerEntity>>,
) {
    for mut container in &mut containers {
        let Some(saved) = reset.take(container.reference, weather.total_hours) else {
            continue;
        };

        container.items = saved.items;
        container.looted = saved.looted;
    }
}

/// Raycasts from the camera and updates the interaction crosshair.
fn update_crosshair(
    mut crosshair: Option<ResMut<CrosshairState>>,
    mut target: ResMut<InteractionTarget>,
    cameras: Query<&GlobalTransform, With<FirstPersonCamera>>,
    players: Query<&Player>,
    physics: Res<GamePhysics>,
    containers: Query<(
        Entity,
        &GlobalTransform,
        &ContainerEntity,
        &InteractionBounds,
    )>,
    doors: Query<(Entity, &GlobalTransform, &InteractionBounds), With<DoorEntity>>,
) {
    let Some(crosshair) = crosshair.as_mut() else {
        return;
    };

    target.target = None;
    crosshair.interactable = false;

    let Some((origin, direction, exclude)) = first_person_view(&cameras, &players) else {
        return;
    };
    let ray = PickRay {
        origin,
        direction,
        physics: &physics,
        exclude,
    };

    if let Some((interactable, _)) = nearest_interactable(&containers, &doors, &ray) {
        target.target = Some(interactable);
        crosshair.interactable = true;
    }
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
    ray: &PickRay<'_>,
) -> Option<(Interactable, f32)> {
    let mut nearest = None;

    for (entity, transform, container, bounds) in containers {
        if container.looted || container.items.is_empty() {
            continue;
        }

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

/// Keeps the overlay inventory count current.
fn sync_overlay(inventory: Res<PlayerInventory>, mut overlay: Option<ResMut<CellOverlay>>) {
    if let Some(overlay) = overlay.as_mut() {
        overlay.inventory = inventory.total().max(0) as usize;
    }
}

#[cfg(test)]
mod tests;
