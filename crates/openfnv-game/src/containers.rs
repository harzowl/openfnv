//! Containers, the player inventory and the first loot interaction.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_engine::{CellOverlay, CrosshairState, FirstPersonCamera};
use openfnv_formats::FormId;

use crate::doors::{DoorActivation, DoorEntity};

/// TEMPORARY: maximum ray distance for an interaction, in game units.
///
/// This is an assumed value. Remove it with #366, which sources the original
/// activation distance.
const INTERACT_RANGE: f32 = 250.0;

/// TEMPORARY: approximate interaction radius for a container or door model.
///
/// This placeholder stands in for the model bounds. Remove it with #366,
/// which replaces the fixed sphere with the model bounds.
const INTERACTABLE_RADIUS: f32 = 96.0;

/// Game hours a detached cell keeps its container contents.
///
/// Documented default 72. Read `iHoursToRespawnCell` instead in #348.
const RESPAWN_HOURS: f64 = 72.0;

/// Saved container state for one reference.
struct SavedContainer {
    /// Remaining item stacks.
    items: Vec<InventoryItem>,

    /// Whether it was emptied.
    looted: bool,

    /// Game hour when the owning cell detached.
    detached_at: f64,

    /// Whether the owning zone vetoes resets.
    never_reset: bool,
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
pub(crate) struct ContainerResetState {
    saved: BTreeMap<FormId, SavedContainer>,
}

impl ContainerResetState {
    /// Saves one container at cell detach time.
    pub(crate) fn save(
        &mut self,
        reference: FormId,
        items: Vec<InventoryItem>,
        looted: bool,
        detached_at: f64,
        never_reset: bool,
    ) {
        self.saved.insert(
            reference,
            SavedContainer {
                items,
                looted,
                detached_at,
                never_reset,
            },
        );
    }

    /// Takes one saved container, returning it only before the reset interval.
    fn take(&mut self, reference: FormId, now: f64) -> Option<SavedContainer> {
        let saved = self.saved.remove(&reference)?;

        (saved.never_reset || now - saved.detached_at < RESPAWN_HOURS).then_some(saved)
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
    containers: Query<(Entity, &GlobalTransform, &ContainerEntity)>,
    doors: Query<(Entity, &GlobalTransform), With<DoorEntity>>,
) {
    let Some(crosshair) = crosshair.as_mut() else {
        return;
    };

    target.target = None;
    crosshair.interactable = false;

    let Ok(camera) = cameras.single() else {
        return;
    };
    let origin = camera.translation();
    let direction = camera.rotation() * Vec3::NEG_Z;
    let mut nearest: Option<(Interactable, f32)> = None;

    for (entity, transform, container) in &containers {
        if container.looted || container.items.is_empty() {
            continue;
        }

        consider_hit(
            &mut nearest,
            Interactable::Container { entity },
            origin,
            direction,
            transform.translation(),
        );
    }

    for (entity, transform) in &doors {
        consider_hit(
            &mut nearest,
            Interactable::Door { entity },
            origin,
            direction,
            transform.translation(),
        );
    }

    if let Some((interactable, _)) = nearest {
        target.target = Some(interactable);
        crosshair.interactable = true;
    }
}

/// Keeps the nearest ray hit within interaction range.
fn consider_hit(
    nearest: &mut Option<(Interactable, f32)>,
    interactable: Interactable,
    origin: Vec3,
    direction: Vec3,
    center: Vec3,
) {
    let Some(distance) = ray_sphere(origin, direction, center, INTERACTABLE_RADIUS) else {
        return;
    };

    if distance <= INTERACT_RANGE && nearest.is_none_or(|(_, best)| distance < best) {
        *nearest = Some((interactable, distance));
    }
}

/// Returns the near ray-sphere hit distance, when the ray hits the sphere.
fn ray_sphere(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let offset = center - origin;
    let projection = offset.dot(direction);

    if projection < 0.0 {
        return None;
    }

    let closest = offset.length_squared() - projection * projection;
    let radius_squared = radius * radius;

    if closest > radius_squared {
        return None;
    }

    let half_chord = (radius_squared - closest).sqrt();
    let near = projection - half_chord;

    Some(if near >= 0.0 {
        near
    } else {
        projection + half_chord
    })
}

/// Keeps the overlay inventory count current.
fn sync_overlay(inventory: Res<PlayerInventory>, mut overlay: Option<ResMut<CellOverlay>>) {
    if let Some(overlay) = overlay.as_mut() {
        overlay.inventory = inventory.total().max(0) as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u32, count: i32) -> InventoryItem {
        InventoryItem {
            item: FormId::from_raw(id),
            label: format!("item-{id}"),
            count,
            kind: InventoryKind::Other,
        }
    }

    fn saved() -> (ContainerResetState, FormId) {
        let id = FormId::from_raw(7);
        let mut reset = ContainerResetState::default();
        reset.save(id, Vec::new(), true, 10.0, false);

        (reset, id)
    }

    #[test]
    fn saved_container_expires_after_the_interval() {
        let (mut reset, id) = saved();
        assert!(reset.take(id, 81.9).is_some());

        let (mut reset, id) = saved();
        assert!(reset.take(id, 82.0).is_none());
    }

    #[test]
    fn never_reset_zones_keep_saved_state() {
        let id = FormId::from_raw(9);
        let mut reset = ContainerResetState::default();
        reset.save(id, Vec::new(), true, 10.0, true);

        assert!(reset.take(id, 10_000.0).is_some());
    }

    #[test]
    fn ray_hits_the_sphere_in_front() {
        let hit = ray_sphere(Vec3::ZERO, Vec3::NEG_Z, Vec3::new(0.0, 0.0, -100.0), 50.0);

        assert!(hit.is_some_and(|distance| (distance - 50.0).abs() < 0.01));
        assert!(ray_sphere(Vec3::ZERO, Vec3::Z, Vec3::new(0.0, 0.0, -100.0), 50.0).is_none());
    }

    #[test]
    fn inventory_consumes_one_unit_and_drops_empty_stacks() {
        let mut inventory = PlayerInventory::default();
        inventory.add(item(1, 2));

        inventory.consume_one(FormId::from_raw(1));
        assert_eq!(inventory.nth(0).map(|item| item.count), Some(1));

        inventory.consume_one(FormId::from_raw(1));
        assert!(inventory.nth(0).is_none());
    }

    #[test]
    fn inventory_merges_stacks_and_counts() {
        let mut inventory = PlayerInventory::default();
        inventory.add(item(1, 2));
        inventory.add(item(1, 3));
        inventory.add(item(2, 1));

        assert_eq!(inventory.total(), 6);
        assert_eq!(inventory.stacks().count(), 2);
    }
}
