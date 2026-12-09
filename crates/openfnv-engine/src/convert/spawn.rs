//! Spawning converted NIF trees as Bevy entities.

use bevy::prelude::*;

use super::{ConvertedEntity, ConvertedNif};

/// Spawns every root of a converted NIF under one placement transform.
///
/// The placement is the reference transform in Bevy space. Child transforms
/// compose parent-first, so the same placement is used for rendering and for
/// the NIF collision bodies.
pub fn spawn_converted_nif(
    commands: &mut Commands,
    nif: &ConvertedNif,
    placement: Transform,
) -> Vec<Entity> {
    nif.roots
        .iter()
        .map(|root| spawn_entity(commands, root, placement, None))
        .collect()
}

/// Spawns one converted entity and its children.
fn spawn_entity(
    commands: &mut Commands,
    node: &ConvertedEntity,
    parent_transform: Transform,
    parent: Option<Entity>,
) -> Entity {
    let transform = parent_transform.mul_transform(node.transform);
    let mut entity = commands.spawn((transform, Visibility::Inherited));

    if let Some(mesh) = &node.mesh {
        entity.insert((
            Mesh3d(mesh.mesh.clone()),
            MeshMaterial3d(mesh.material.handle.clone()),
        ));
    }

    if let Some(parent) = parent {
        entity.insert(ChildOf(parent));
    }

    let id = entity.id();
    for child in &node.children {
        spawn_entity(commands, child, transform, Some(id));
    }

    id
}
