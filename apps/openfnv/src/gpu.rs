//! GPU adapter reporting for `doctor --full`.

use anyhow::{Context, Result};

/// Returns a one-line adapter description.
pub fn description() -> Result<String> {
    let instance = wgpu::Instance::default();
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .context("no GPU adapter")?;
    let info = adapter.get_info();

    Ok(format!(
        "{} backend={:?} driver={} driver_info={} device_type={:?} vram=not-exposed",
        info.name, info.backend, info.driver, info.driver_info, info.device_type
    ))
}
