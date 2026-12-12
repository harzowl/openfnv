//! Spawning converted NIF trees as Bevy entities.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{ConvertedEntity, ConvertedNif};

/// Spawns every root of a converted NIF under one placement transform.
///
/// The placement is the reference transform in Bevy space. Roots get the
/// placement composed with their local transform; children keep local
/// transforms and inherit the parent through [`ChildOf`], so Bevy applies the
/// hierarchy exactly once. This matches the NIF collision path, which uses the
/// scene's composed world transforms once.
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
    placement: Transform,
    parent: Option<Entity>,
) -> Entity {
    let transform = if parent.is_some() {
        node.transform
    } else {
        placement.mul_transform(node.transform)
    };
    let mut entity = commands.spawn((transform, Visibility::Inherited));

    if let Some(mesh) = &node.mesh {
        entity.insert((
            Mesh3d(mesh.mesh.clone()),
            MeshMaterial3d(mesh.material.handle.clone()),
        ));

        if !mesh.material.surface.casts_shadow() {
            entity.insert(NotShadowCaster);
        }
    }

    if let Some(parent) = parent {
        entity.insert(ChildOf(parent));
    }

    let id = entity.id();

    for child in &node.children {
        spawn_entity(commands, child, placement, Some(id));
    }

    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert::{ConvertedMaterial, ConvertedMesh, SurfaceState};
    use bevy::ecs::world::CommandQueue;

    fn node(name: &str, translation: Vec3, children: Vec<ConvertedEntity>) -> ConvertedEntity {
        ConvertedEntity {
            name: name.to_string(),
            transform: Transform::from_translation(translation),
            mesh: None,
            children,
        }
    }

    fn shaped(surface: SurfaceState) -> ConvertedEntity {
        ConvertedEntity {
            name: "shape".to_string(),
            transform: Transform::default(),
            mesh: Some(ConvertedMesh {
                mesh: Handle::default(),
                material: ConvertedMaterial {
                    handle: Handle::default(),
                    surface,
                },
                bounds: bevy::math::bounding::Aabb3d::new(Vec3::ZERO, Vec3::ONE),
            }),
            children: Vec::new(),
        }
    }

    fn spawn_into(world: &mut World, entity: ConvertedEntity) -> Entity {
        let scene = ConvertedNif {
            roots: vec![entity],
        };
        let mut queue = CommandQueue::default();
        let roots = {
            let mut commands = Commands::new(&mut queue, world);
            spawn_converted_nif(&mut commands, &scene, Transform::IDENTITY)
        };
        queue.apply(world);

        roots[0]
    }

    #[test]
    fn blended_shapes_are_not_shadow_casters() {
        let mut world = World::new();
        let root = spawn_into(
            &mut world,
            shaped(SurfaceState {
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
        );

        assert!(world.get::<NotShadowCaster>(root).is_some());
    }

    #[test]
    fn opaque_shapes_keep_casting_shadows() {
        let mut world = World::new();
        let root = spawn_into(&mut world, shaped(SurfaceState::default()));

        assert!(world.get::<NotShadowCaster>(root).is_none());
    }

    #[test]
    fn child_transforms_stay_local_under_their_parent() {
        let child = node("child", Vec3::new(10.0, 0.0, 0.0), Vec::new());
        let root = node("root", Vec3::new(0.0, 5.0, 0.0), vec![child]);
        let scene = ConvertedNif { roots: vec![root] };
        let placement = Transform::from_xyz(100.0, 0.0, 0.0);

        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let roots = {
            let mut commands = Commands::new(&mut queue, &world);
            spawn_converted_nif(&mut commands, &scene, placement)
        };
        queue.apply(&mut world);

        let root_entity = roots[0];
        let root_transform = world
            .get::<Transform>(root_entity)
            .expect("root has a transform");
        assert_eq!(root_transform.translation, Vec3::new(100.0, 5.0, 0.0));

        let mut query = world.query::<(Entity, &Transform, &ChildOf)>();
        let (_, child_transform, parent) = query.single(&world).expect("one child");
        assert_eq!(parent.parent(), root_entity);
        assert_eq!(child_transform.translation, Vec3::new(10.0, 0.0, 0.0));
    }
}
