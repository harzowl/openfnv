//! Inverted-hull outline for the active interaction target.

use bevy::camera::primitives::MeshAabb;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use openfnv_formats::FormId;

use crate::containers::ContainerEntity;
use crate::doors::DoorEntity;
use crate::interaction::InteractionTarget;
use crate::pickup::WorldItem;

/// World-space thickness of the outline rim, in game units.
const OUTLINE_WIDTH: f32 = 2.0;

/// Colour of the active-interactable outline.
const OUTLINE_COLOR: Color = Color::srgb(1.0, 0.75, 0.15);

/// Ties a spawned model root to the reference that owns it.
#[derive(Debug, Clone, Copy, Component)]
pub(crate) struct ReferenceModel {
    /// The owning reference FormID.
    pub(crate) reference: FormId,
}

/// Marks one outline shell.
#[derive(Debug, Clone, Copy, Component)]
pub(crate) struct Outline;

/// The outline shells currently attached to the target.
#[derive(Debug, Default, Resource)]
pub(crate) struct ActiveOutline {
    /// Anchor entity the shells belong to.
    anchor: Option<Entity>,

    /// Reference the shells belong to.
    reference: Option<FormId>,

    /// Spawned outline shells.
    shells: Vec<Entity>,

    /// Shared outline material.
    material: Option<Handle<StandardMaterial>>,
}

/// Queries and assets used to outline the current target.
#[derive(SystemParam)]
pub(crate) struct OutlineWorld<'w, 's> {
    /// The current crosshair target.
    target: Res<'w, InteractionTarget>,

    /// Container anchors.
    containers: Query<'w, 's, &'static ContainerEntity>,

    /// Door anchors.
    doors: Query<'w, 's, &'static DoorEntity>,

    /// Pickup anchors.
    items: Query<'w, 's, &'static WorldItem>,

    /// Spawned model roots.
    roots: Query<'w, 's, (Entity, &'static ReferenceModel)>,

    /// Scene hierarchy links.
    children: Query<'w, 's, &'static Children>,

    /// Renderable model meshes.
    meshes: Query<'w, 's, (&'static Mesh3d, &'static Transform), Without<Outline>>,

    /// Mesh assets used for bounds.
    mesh_assets: Option<Res<'w, Assets<Mesh>>>,

    /// Material assets used for the outline shell.
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,

    /// Current shells.
    active: ResMut<'w, ActiveOutline>,
}

impl OutlineWorld<'_, '_> {
    /// Returns the reference owned by one anchor entity.
    fn reference_for(&self, anchor: Option<Entity>) -> Option<FormId> {
        let entity = anchor?;

        self.containers
            .get(entity)
            .map(|container| container.reference)
            .or_else(|_| self.doors.get(entity).map(|door| door.reference))
            .or_else(|_| self.items.get(entity).map(|item| item.reference))
            .ok()
    }

    /// Removes every shell from the previous target.
    fn clear(&mut self, commands: &mut Commands) {
        for shell in self.active.shells.drain(..) {
            commands.entity(shell).try_despawn();
        }
    }

    /// Adds one shell per mesh owned by the reference.
    fn spawn_shells(&mut self, reference: FormId, commands: &mut Commands) {
        let (Some(mesh_assets), Some(materials)) =
            (self.mesh_assets.as_deref(), self.materials.as_deref_mut())
        else {
            return;
        };
        let material = self
            .active
            .material
            .get_or_insert_with(|| materials.add(outline_material()))
            .clone();

        for (root, model) in &self.roots {
            if model.reference != reference {
                continue;
            }

            for entity in std::iter::once(root).chain(self.children.iter_descendants(root)) {
                let Ok((mesh3d, _)) = self.meshes.get(entity) else {
                    continue;
                };
                let Some(aabb) = mesh_assets.get(&mesh3d.0).and_then(MeshAabb::compute_aabb) else {
                    continue;
                };

                let shell = commands
                    .spawn((
                        Mesh3d(mesh3d.0.clone()),
                        MeshMaterial3d(material.clone()),
                        outline_transform(Vec3::from(aabb.center), aabb.half_extents.length()),
                        ChildOf(entity),
                        Visibility::Inherited,
                        Outline,
                        NotShadowCaster,
                    ))
                    .id();
                self.active.shells.push(shell);
            }
        }
    }
}

/// Rebuilds the outline when the interaction target changes.
pub(crate) fn sync_outline(mut world: OutlineWorld, mut commands: Commands) {
    let anchor = world.target.entity();
    let reference = world.reference_for(anchor);

    if world.active.anchor == anchor && world.active.reference == reference {
        return;
    }

    world.clear(&mut commands);
    world.active.anchor = anchor;
    world.active.reference = reference;

    if let Some(reference) = reference {
        world.spawn_shells(reference, &mut commands);
    }
}

/// Expands a mesh around its centre so the rim is about `OUTLINE_WIDTH` wide.
fn outline_transform(center: Vec3, radius: f32) -> Transform {
    let radius = radius.max(1.0);
    let scale = 1.0 + OUTLINE_WIDTH / radius;

    Transform {
        translation: center * (1.0 - scale),
        scale: Vec3::splat(scale),
        ..default()
    }
}

/// Builds the unlit backface material used by the outline shell.
fn outline_material() -> StandardMaterial {
    StandardMaterial {
        base_color: OUTLINE_COLOR,
        unlit: true,
        cull_mode: Some(Face::Front),
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_expands_around_the_mesh_centre() {
        let transform = outline_transform(Vec3::new(10.0, 20.0, 30.0), 10.0);

        assert!((transform.scale.x - 1.2).abs() < 0.001);
        assert!((transform.translation - Vec3::new(-2.0, -4.0, -6.0)).length() < 0.001);
    }
}
