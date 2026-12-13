//! Mesh upload to vertex and index buffers.

use openfnv_formats_nif::Mesh;
use wgpu::util::DeviceExt;

use crate::vertex::Vertex;

/// One uploaded mesh.
pub struct GpuMesh {
    /// World-space vertices.
    vertices: wgpu::Buffer,

    /// Triangle indices.
    indices: wgpu::Buffer,

    /// Number of indices.
    index_count: u32,
}

impl GpuMesh {
    /// Uploads a NIF mesh, returning `None` when it has no triangles.
    #[must_use]
    pub fn upload(device: &wgpu::Device, mesh: &Mesh) -> Option<Self> {
        Self::from_parts(device, &Vertex::from_mesh(mesh), &mesh.geometry.indices)
    }

    /// Uploads prepared vertices and indices, returning `None` when empty.
    #[must_use]
    pub fn from_parts(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Option<Self> {
        if vertices.is_empty() || indices.is_empty() {
            return None;
        }

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("openfnv vertices"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("openfnv indices"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Some(Self {
            vertices: vertex_buffer,
            indices: index_buffer,
            index_count: indices.len() as u32,
        })
    }

    /// Returns the vertex buffer.
    #[must_use]
    pub const fn vertices(&self) -> &wgpu::Buffer {
        &self.vertices
    }

    /// Returns the index buffer.
    #[must_use]
    pub const fn indices(&self) -> &wgpu::Buffer {
        &self.indices
    }

    /// Returns the number of indices.
    #[must_use]
    pub const fn index_count(&self) -> u32 {
        self.index_count
    }
}
