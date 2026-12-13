//! Headless wgpu device adoption.

use openfnv_formats_dds::Dds;
use openfnv_formats_nif::Mesh;

use crate::{GpuMesh, GpuTexture, TerrainMesh};

/// A renderer GPU could not be created.
#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    /// No adapter matched the requested backends.
    #[error("no compatible GPU adapter")]
    NoAdapter,

    /// The adapter could not create a device.
    #[error("cannot create the GPU device: {source}")]
    Device {
        /// The wgpu request error.
        #[from]
        source: wgpu::RequestDeviceError,
    },
}

/// Returns the optional features this renderer can use.
fn supported_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    let available = adapter.features();
    let wanted = wgpu::Features::TEXTURE_COMPRESSION_BC;

    available & wanted
}

/// The wgpu instance, adapter, device and queue.
pub struct Gpu {
    /// The instance that owns the adapter.
    instance: wgpu::Instance,

    /// The selected adapter.
    adapter: wgpu::Adapter,

    /// The logical device.
    device: wgpu::Device,

    /// The submission queue.
    queue: wgpu::Queue,
}

impl Gpu {
    /// Requests a headless adapter and device.
    pub async fn request() -> Result<Self, GpuError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .map_err(|_| GpuError::NoAdapter)?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_features: supported_features(&adapter),
                ..wgpu::DeviceDescriptor::default()
            })
            .await?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    /// Requests a headless adapter and device, returning `None` when unavailable.
    #[must_use]
    pub fn headless() -> Option<Self> {
        pollster::block_on(Self::request()).ok()
    }

    /// Returns the adapter information.
    #[must_use]
    pub fn adapter_info(&self) -> wgpu::AdapterInfo {
        self.adapter.get_info()
    }

    /// Returns the device.
    #[must_use]
    pub const fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Returns the queue.
    #[must_use]
    pub const fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Returns the instance.
    #[must_use]
    pub const fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }

    /// Uploads a NIF mesh, returning `None` when it has no triangles.
    #[must_use]
    pub fn upload_mesh(&self, mesh: &Mesh) -> Option<GpuMesh> {
        GpuMesh::upload(&self.device, mesh)
    }

    /// Uploads one terrain quadrant.
    #[must_use]
    pub fn upload_terrain(&self, mesh: &TerrainMesh) -> Option<GpuMesh> {
        GpuMesh::from_parts(&self.device, &mesh.vertices, &mesh.indices)
    }

    /// Uploads every mip level of a DDS texture.
    #[must_use]
    pub fn upload_texture(&self, dds: &Dds) -> Option<GpuTexture> {
        GpuTexture::upload(&self.device, &self.queue, dds)
    }
}
