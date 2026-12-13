//! Vertex data ready for upload.

use openfnv_formats_nif::Mesh;

/// Attributes accepted by the static shader, in location order.
static ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4];

/// One vertex with a world-space position, normal and the first UV set.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// World-space position.
    pub position: [f32; 3],

    /// World-space normal, unit length.
    pub normal: [f32; 3],

    /// First texture coordinate.
    pub uv: [f32; 2],

    /// Vertex colour, white when the source has none.
    pub color: [f32; 4],
}

impl Vertex {
    /// Describes the vertex buffer layout accepted by the static shader.
    #[must_use]
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }

    /// Builds world-space vertices for one mesh.
    ///
    /// Missing normals become the up axis and missing UVs become zero.
    #[must_use]
    pub fn from_mesh(mesh: &Mesh) -> Vec<Self> {
        let geometry = &mesh.geometry;
        let normal_matrix = normal_matrix(&mesh.world);

        geometry
            .positions
            .iter()
            .enumerate()
            .map(|(index, position)| Self {
                position: transform_point(&mesh.world, *position),
                normal: geometry
                    .normals
                    .get(index)
                    .map_or([0.0, 1.0, 0.0], |normal| {
                        normalize(transform_vector(&normal_matrix, *normal))
                    }),
                uv: geometry.uvs.get(index).copied().unwrap_or([0.0, 0.0]),
                color: geometry
                    .colors
                    .get(index)
                    .copied()
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]),
            })
            .collect()
    }
}

/// Applies a row-major 4x4 transform to a point.
fn transform_point(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    let x = point[0];
    let y = point[1];
    let z = point[2];

    [
        matrix[0][0] * x + matrix[0][1] * y + matrix[0][2] * z + matrix[0][3],
        matrix[1][0] * x + matrix[1][1] * y + matrix[1][2] * z + matrix[1][3],
        matrix[2][0] * x + matrix[2][1] * y + matrix[2][2] * z + matrix[2][3],
    ]
}

/// Applies a row-major 4x4 transform to a direction.
fn transform_vector(matrix: &[[f32; 4]; 4], vector: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * vector[0] + matrix[0][1] * vector[1] + matrix[0][2] * vector[2],
        matrix[1][0] * vector[0] + matrix[1][1] * vector[1] + matrix[1][2] * vector[2],
        matrix[2][0] * vector[0] + matrix[2][1] * vector[1] + matrix[2][2] * vector[2],
    ]
}

/// Inverts and transposes the upper 3x3 rotation, keeping scale-dependent
/// normals usable.
fn normal_matrix(world: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let inverse = inverse_upper_3x3(world);

    [
        [inverse[0][0], inverse[1][0], inverse[2][0], 0.0],
        [inverse[0][1], inverse[1][1], inverse[2][1], 0.0],
        [inverse[0][2], inverse[1][2], inverse[2][2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Inverts the upper-left 3x3 block, or returns identity when singular.
fn inverse_upper_3x3(matrix: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let a = matrix[0][0];
    let b = matrix[0][1];
    let c = matrix[0][2];
    let d = matrix[1][0];
    let e = matrix[1][1];
    let f = matrix[1][2];
    let g = matrix[2][0];
    let h = matrix[2][1];
    let i = matrix[2][2];

    let determinant = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);

    if determinant.abs() < f32::EPSILON {
        return [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
    }

    let scale = determinant.recip();

    [
        [
            (e * i - f * h) * scale,
            (c * h - b * i) * scale,
            (b * f - c * e) * scale,
            0.0,
        ],
        [
            (f * g - d * i) * scale,
            (a * i - c * g) * scale,
            (c * d - a * f) * scale,
            0.0,
        ],
        [
            (d * h - e * g) * scale,
            (b * g - a * h) * scale,
            (a * e - b * d) * scale,
            0.0,
        ],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Returns a unit vector, falling back to up for a zero vector.
fn normalize(vector: [f32; 3]) -> [f32; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();

    if length <= f32::EPSILON {
        return [0.0, 1.0, 0.0];
    }

    [vector[0] / length, vector[1] / length, vector[2] / length]
}
