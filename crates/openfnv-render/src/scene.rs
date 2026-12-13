//! Draw items and draw order.

use openfnv_formats_nif::{Mesh, Scene};

use crate::state::PipelineKey;
use crate::{BlendMode, RenderMaterial};

/// One mesh ready to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawItem {
    /// Mesh data.
    pub mesh: Mesh,

    /// Render material.
    pub material: RenderMaterial,

    /// Cached pipeline key.
    pub key: PipelineKey,

    /// Distance from the camera to the mesh origin.
    pub distance: f32,
}

/// A scene split into opaque and blended draws.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderScene {
    /// Opaque draws, grouped by pipeline in scene order.
    pub opaque: Vec<DrawItem>,

    /// Blended draws, back to front.
    pub blended: Vec<DrawItem>,
}

impl RenderScene {
    /// Builds the draw lists from a NIF scene and camera position.
    #[must_use]
    pub fn build(scene: Scene, camera: [f32; 3]) -> Self {
        let mut result = Self::default();

        for mesh in scene.meshes {
            let material = RenderMaterial::from_nif(&mesh.material);
            let key = PipelineKey::from_render(&material);
            let origin = [mesh.world[0][3], mesh.world[1][3], mesh.world[2][3]];
            let distance = ((origin[0] - camera[0]).powi(2)
                + (origin[1] - camera[1]).powi(2)
                + (origin[2] - camera[2]).powi(2))
            .sqrt();
            let item = DrawItem {
                mesh,
                material,
                key,
                distance,
            };

            if matches!(key.state.blend, BlendMode::Opaque) {
                result.opaque.push(item);
            } else {
                result.blended.push(item);
            }
        }

        result.opaque.sort_by_key(|item| item.key);
        result
            .blended
            .sort_by(|left, right| right.distance.total_cmp(&left.distance));

        result
    }

    /// Returns whether both lists are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.opaque.is_empty() && self.blended.is_empty()
    }
}
