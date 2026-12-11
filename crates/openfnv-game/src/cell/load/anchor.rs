//! Interaction anchors spawned for one placed reference.

use bevy::prelude::*;
use openfnv_engine::ColliderHandle;
use openfnv_formats::esm::{Container, Creature, Reference, ReferencePlacement, ReferenceTeleport};

use super::super::static_models::{
    PlacedItem, reference_base_bounds, reference_base_label, reference_transform,
};
use super::model::ReferenceSpawn;
use crate::containers::ContainerEntity;
use crate::doors::DoorEntity;
use crate::leveled::resolve_container_items;
use crate::pickup::WorldItem;
use crate::raycast::InteractionBounds;

/// A loose item plus the spawned geometry that belongs to it.
pub(super) struct SpawnedItem {
    /// The item base.
    pub(super) item: PlacedItem,

    /// Spawned model roots.
    pub(super) roots: Vec<Entity>,

    /// Colliders added for those roots.
    pub(super) colliders: Vec<ColliderHandle>,
}

/// Spawns the container and map-marker anchors for one reference.
pub(super) fn spawn_reference_anchors(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    container: Option<Container>,
    actor: Option<Creature>,
    item: Option<SpawnedItem>,
    visual_bounds: Option<InteractionBounds>,
) {
    let Some(placement) = reference.placement else {
        return;
    };

    if let Some(container) = container {
        spawn_container_anchor(
            commands,
            spawn,
            reference,
            placement,
            &container,
            visual_bounds,
        );
    }

    if let Some(teleport) = reference.teleport {
        spawn_door_anchor(
            commands,
            spawn,
            reference,
            placement,
            teleport,
            visual_bounds,
        );
    }

    if let Some(creature) = actor {
        super::actor_anchor::spawn(commands, spawn, reference, placement, creature);
    }

    if let Some(item) = item {
        spawn_pickup_anchor(commands, spawn, reference, placement, item, visual_bounds);
    }
}

/// Spawns one interaction anchor at the reference transform.
fn spawn_anchor<B: Bundle>(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: ReferencePlacement,
    bundle: B,
    bounds: Option<InteractionBounds>,
) {
    let mut entity = commands.spawn((
        bundle,
        reference_transform(reference, placement),
        ChildOf(spawn.parent),
        Visibility::Inherited,
    ));

    if let Some(bounds) = bounds {
        entity.insert(bounds);
    }
}

/// Returns the visual bounds, then the base interaction bounds.
fn interaction_bounds(
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    visual_bounds: Option<InteractionBounds>,
) -> Option<InteractionBounds> {
    visual_bounds.or_else(|| {
        reference_base_bounds(spawn.sources.order, spawn.sources.plugin, reference)
            .and_then(InteractionBounds::from_object_bounds)
    })
}

/// Spawns the invisible interaction anchor for one load door.
fn spawn_door_anchor(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: ReferencePlacement,
    teleport: ReferenceTeleport,
    visual_bounds: Option<InteractionBounds>,
) {
    let label = reference_base_label(spawn.sources.order, spawn.sources.plugin, reference)
        .unwrap_or_else(|| "Door".to_string());
    let bounds = interaction_bounds(spawn, reference, visual_bounds);

    spawn_anchor(
        commands,
        spawn,
        reference,
        placement,
        DoorEntity {
            reference: reference.form_id,
            label,
            teleport,
        },
        bounds,
    );
}

/// Spawns the invisible interaction anchor for one container reference.
fn spawn_container_anchor(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: ReferencePlacement,
    container: &Container,
    visual_bounds: Option<InteractionBounds>,
) {
    let label = container
        .full_name
        .as_ref()
        .or(container.editor_id.as_ref())
        .map_or_else(|| "Container".to_string(), |name| name.as_str().to_string());
    let items = resolve_container_items(
        spawn.sources.order,
        spawn.sources.plugin,
        reference.form_id,
        spawn.sources.player_level,
        spawn.sources.session_seed,
        &container.items,
    );
    let bounds = visual_bounds.or_else(|| {
        container
            .object_bounds
            .and_then(InteractionBounds::from_object_bounds)
    });

    spawn_anchor(
        commands,
        spawn,
        reference,
        placement,
        ContainerEntity {
            reference: reference.form_id,
            label,
            items,
            looted: false,
        },
        bounds,
    );
}

/// Spawns the invisible interaction anchor for one loose world item.
fn spawn_pickup_anchor(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: ReferencePlacement,
    spawned: SpawnedItem,
    visual_bounds: Option<InteractionBounds>,
) {
    let bounds = interaction_bounds(spawn, reference, visual_bounds);

    spawn_anchor(
        commands,
        spawn,
        reference,
        placement,
        WorldItem {
            reference: reference.form_id,
            item: spawned.item.item,
            label: spawned.item.label,
            weight: spawned.item.weight,
            kind: spawned.item.kind,
            roots: spawned.roots,
            colliders: spawned.colliders,
        },
        bounds,
    );
}
