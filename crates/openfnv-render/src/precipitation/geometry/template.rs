//! Particle template geometry: generated billboard quads or a mesh copy.

use openfnv_core::{Position, TextureCoordinate};
use openfnv_formats_nif::{PrecipitationMesh, PrecipitationTemplate};

/// Maximum quad count so four vertices per quad fit in sixteen-bit indices.
const QUAD_COUNT_CAP: u16 = 0x3fff;

/// Maximum vertex count in one generated precipitation shape.
const MAX_VERTICES: u32 = 0xffff;

/// Quad template corner signs.
const QUAD_CORNERS: [Position; 4] = [
    Position::from_xz(-1.0, -1.0),
    Position::from_xz(1.0, -1.0),
    Position::from_xz(1.0, 1.0),
    Position::from_xz(-1.0, 1.0),
];

/// Quad template texture coordinates.
const QUAD_UVS: [TextureCoordinate; 4] = [
    TextureCoordinate::new(0.0, 1.0),
    TextureCoordinate::new(1.0, 1.0),
    TextureCoordinate::new(1.0, 0.0),
    TextureCoordinate::new(0.0, 0.0),
];

/// Quad template triangle indices.
const QUAD_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// Template geometry repeated for every particle.
pub(super) struct Template {
    /// Template vertex positions in local template space.
    pub(super) positions: Vec<Position>,

    /// Template vertex texture coordinates.
    pub(super) uvs: Vec<TextureCoordinate>,

    /// Flat triangle indices repeated for each particle.
    pub(super) indices: Vec<u32>,

    /// Maximum particle count before the vertex-count cap.
    pub(super) count_cap: u16,
}

impl Template {
    /// Builds the template positions, UVs, indices and particle count cap.
    pub(super) fn from_template(
        template: &PrecipitationTemplate,
        initial_radius: f32,
    ) -> Option<Self> {
        match template {
            PrecipitationTemplate::Quad => Some(Self {
                positions: QUAD_CORNERS
                    .iter()
                    .map(|corner| corner.scaled(initial_radius))
                    .collect(),
                uvs: QUAD_UVS.to_vec(),
                indices: QUAD_INDICES.to_vec(),
                count_cap: QUAD_COUNT_CAP,
            }),
            PrecipitationTemplate::Mesh { geometry } => mesh_template(geometry),
        }
    }
}

/// Builds a mesh-particle template with the vertex-count cap.
fn mesh_template(geometry: &PrecipitationMesh) -> Option<Template> {
    let vertices = geometry.positions.len();

    if vertices == 0 || geometry.indices.is_empty() {
        return None;
    }

    let cap = MAX_VERTICES / vertices as u32;

    if cap == 0 {
        return None;
    }

    let uvs = geometry
        .positions
        .iter()
        .enumerate()
        .map(|(index, _)| {
            geometry
                .uvs
                .get(index)
                .copied()
                .unwrap_or_else(TextureCoordinate::default)
        })
        .collect();

    Some(Template {
        positions: geometry.positions.clone(),
        uvs,
        indices: geometry.indices.clone(),
        count_cap: cap.min(u32::from(u16::MAX)) as u16,
    })
}

impl Template {
    /// Builds repeated flat triangle indices for all particles.
    pub(super) fn repeated_indices(&self, count: u16) -> Vec<u32> {
        let verts = self.positions.len() as u32;
        let mut indices = Vec::with_capacity(self.indices.len() * usize::from(count));

        for particle in 0..u32::from(count) {
            let base = particle * verts;

            for index in &self.indices {
                indices.push(index + base);
            }
        }

        indices
    }
}
