//! Skeleton and face-mesh derived head focus anchors for dialogue cameras.

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position};
use openfnv_world::World;

use crate::{Model, ModelCache, actor_head_model, race_actor_parts};

/// Boundary radius used when the head mesh has no renderable bounds.
const FALLBACK_HEAD_RADIUS: f32 = 32.0;

/// Bounding sphere around an actor's head in skeleton model space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorHeadFocus {
    /// Head bound centre in actor model space.
    pub center: Position,

    /// Head bound radius in model units before actor scale.
    pub radius: f32,
}

/// Computes an actor's head focus anchor from its skeleton and head mesh.
#[must_use]
pub fn actor_base_head_focus(
    world: &World,
    cache: &ModelCache,
    assets: &AssetSource,
    base: FormId,
) -> Option<ActorHeadFocus> {
    let actor = world.actor_base_by_form(base)?;
    let skeleton = cache.model(assets, actor.model.as_deref()?)?;
    let anchor = skeleton
        .node_matrix("Bip01 Head")
        .map(|matrix| matrix.transform_point(Position::ZERO))?;
    let race = actor.race?;
    let parts = race_actor_parts(world, race, actor.is_female());
    let head_model = actor_head_model(&parts).and_then(|path| cache.model(assets, path))?;

    let Some((center, radius)) = head_mesh_bounds(&head_model) else {
        return Some(ActorHeadFocus {
            center: anchor,
            radius: FALLBACK_HEAD_RADIUS,
        });
    };
    let head_bone = head_model
        .node_matrix("Bip01 Head")
        .map(|matrix| matrix.transform_point(Position::ZERO))
        .unwrap_or(anchor);
    let offset = Position::new(
        center.x - head_bone.x,
        center.y - head_bone.y,
        center.z - head_bone.z,
    );

    Some(ActorHeadFocus {
        center: Position::new(
            anchor.x + offset.x,
            anchor.y + offset.y,
            anchor.z + offset.z,
        ),
        radius,
    })
}

/// Returns model-space bounds of every head mesh vertex.
fn head_mesh_bounds(model: &Model) -> Option<(Position, f32)> {
    let scene = model.scene()?;
    let mut minimum = Position::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut maximum = Position::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut found = false;

    for mesh in &scene.meshes {
        for vertex in &mesh.geometry.positions {
            let point = mesh.world.transform_point(*vertex);

            minimum.x = minimum.x.min(point.x);
            minimum.y = minimum.y.min(point.y);
            minimum.z = minimum.z.min(point.z);
            maximum.x = maximum.x.max(point.x);
            maximum.y = maximum.y.max(point.y);
            maximum.z = maximum.z.max(point.z);
            found = true;
        }
    }

    if !found {
        return None;
    }

    let center = Position::new(
        (minimum.x + maximum.x) * 0.5,
        (minimum.y + maximum.y) * 0.5,
        (minimum.z + maximum.z) * 0.5,
    );
    let half_x = (maximum.x - minimum.x) * 0.5;
    let half_y = (maximum.y - minimum.y) * 0.5;
    let half_z = (maximum.z - minimum.z) * 0.5;
    let radius = (half_x * half_x + half_y * half_y + half_z * half_z).sqrt();

    Some((center, radius))
}
