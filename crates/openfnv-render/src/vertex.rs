//! Vertex data ready for a host mesh.

use openfnv_core::{Direction, Position, Rgba, TextureCoordinate, TransformMatrix, TransformRow};
use openfnv_formats_nif::Mesh;

use crate::math::normalize;

/// One vertex with a world-space position, normal and the first UV set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    /// World-space position.
    pub position: Position,

    /// World-space normal, unit length.
    pub normal: Direction,

    /// First texture coordinate.
    pub uv: TextureCoordinate,

    /// Vertex colour, white when the source has none.
    pub color: Rgba,
}

impl Vertex {
    /// Builds world-space vertices for one mesh.
    ///
    /// Missing normals become the up axis and missing UVs become zero.
    #[must_use]
    pub fn from_mesh(mesh: &Mesh) -> Vec<Self> {
        Self::from_mesh_with_world(mesh, &mesh.world)
    }

    /// Builds world-space vertices from one mesh placed by `world`.
    ///
    /// The source geometry is borrowed and transformed directly, so placement
    /// does not clone positions, normals, UVs or colours.
    #[must_use]
    pub fn from_mesh_with_world(mesh: &Mesh, world: &TransformMatrix) -> Vec<Self> {
        let geometry = &mesh.geometry;
        let normal_matrix = normal_matrix(world);

        geometry
            .positions
            .iter()
            .enumerate()
            .map(|(index, position)| Self {
                position: transform_point(world, *position),
                normal: geometry
                    .normals
                    .get(index)
                    .map_or(Direction::new(0.0, 1.0, 0.0), |normal| {
                        normalize(normal_matrix.transform_direction(*normal))
                    }),
                uv: geometry.uvs.get(index).copied().unwrap_or_default(),
                color: geometry
                    .colors
                    .get(index)
                    .copied()
                    .unwrap_or(Rgba::new(1.0, 1.0, 1.0, 1.0)),
            })
            .collect()
    }
}

/// Applies a row-major 4x4 transform to a point.
fn transform_point(matrix: &TransformMatrix, point: Position) -> Position {
    matrix.transform_point(point)
}

/// Inverts and transposes the upper 3x3 rotation, keeping scale-dependent
/// normals usable.
fn normal_matrix(world: &TransformMatrix) -> TransformMatrix {
    let inverse = inverse_upper_3x3(world);

    TransformMatrix::new(
        TransformRow::new(
            inverse.first_row.x,
            inverse.second_row.x,
            inverse.third_row.x,
            0.0,
        ),
        TransformRow::new(
            inverse.first_row.y,
            inverse.second_row.y,
            inverse.third_row.y,
            0.0,
        ),
        TransformRow::new(
            inverse.first_row.z,
            inverse.second_row.z,
            inverse.third_row.z,
            0.0,
        ),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    )
}

/// Inverts the upper-left 3x3 block, or returns identity when singular.
fn inverse_upper_3x3(matrix: &TransformMatrix) -> TransformMatrix {
    let a = matrix.first_row.x;
    let b = matrix.first_row.y;
    let c = matrix.first_row.z;
    let d = matrix.second_row.x;
    let e = matrix.second_row.y;
    let f = matrix.second_row.z;
    let g = matrix.third_row.x;
    let h = matrix.third_row.y;
    let i = matrix.third_row.z;

    let determinant = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);

    if determinant.abs() < f32::EPSILON {
        return TransformMatrix::IDENTITY;
    }

    let scale = determinant.recip();

    TransformMatrix::new(
        TransformRow::new(
            (e * i - f * h) * scale,
            (c * h - b * i) * scale,
            (b * f - c * e) * scale,
            0.0,
        ),
        TransformRow::new(
            (f * g - d * i) * scale,
            (a * i - c * g) * scale,
            (c * d - a * f) * scale,
            0.0,
        ),
        TransformRow::new(
            (d * h - e * g) * scale,
            (b * g - a * h) * scale,
            (a * e - b * d) * scale,
            0.0,
        ),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    )
}
