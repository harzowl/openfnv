//! Shared skeleton sampling and skinned vertex helpers for actor renderers.

use std::collections::HashMap;

use openfnv_core::TransformMatrix;
use openfnv_formats_kf::KfPose;
use openfnv_formats_nif::{Mesh as NifMesh, SceneNode};
use openfnv_models::{Model, SkinnedVertices, pose_hierarchy_locals};

/// Poses a skeleton hierarchy from one sampled KF clip.
///
/// Track channels with NIF sentinel values keep the bind-pose local component
/// from `hierarchy`.
pub(crate) fn hierarchy_pose(
    hierarchy: &[SceneNode],
    sampled: &KfPose,
) -> HashMap<String, TransformMatrix> {
    let base_locals: HashMap<&str, TransformMatrix> = hierarchy
        .iter()
        .filter_map(|node| node.name.as_deref().map(|name| (name, node.local)))
        .collect();
    let locals: HashMap<String, TransformMatrix> = sampled
        .nodes
        .iter()
        .map(|(name, transform)| {
            let base = base_locals
                .get(name.as_str())
                .copied()
                .unwrap_or(TransformMatrix::IDENTITY);

            (name.clone(), transform.compose_over(base))
        })
        .collect();

    pose_hierarchy_locals(hierarchy, &locals)
}

/// Replaces part bind nodes with skeleton-space matrices from an animation.
pub(crate) fn posed_bind_nodes(
    model: &Model,
    hierarchy_pose: Option<&HashMap<String, TransformMatrix>>,
) -> HashMap<String, TransformMatrix> {
    let mut nodes = model.bind_nodes().clone();

    if let Some(hierarchy_pose) = hierarchy_pose {
        for (name, matrix) in &mut nodes {
            if let Some(animated) = hierarchy_pose.get(name) {
                *matrix = *animated;
            }
        }
    }

    nodes
}

/// Skins one NIF mesh with supplied model-space positions and bone matrices.
pub(crate) fn skinned_vertices(
    mesh: &NifMesh,
    positions: &[openfnv_core::Position],
    pose: &HashMap<String, TransformMatrix>,
) -> SkinnedVertices {
    openfnv_models::skin_mesh_positions(mesh, positions, pose)
}

/// Skins one NIF mesh with supplied model-space positions and normals.
pub(crate) fn skinned_vertices_with_normals(
    mesh: &NifMesh,
    positions: &[openfnv_core::Position],
    normals: &[openfnv_core::Direction],
    pose: &HashMap<String, TransformMatrix>,
) -> SkinnedVertices {
    openfnv_models::skin_mesh_positions_and_normals(mesh, positions, normals, pose)
}
