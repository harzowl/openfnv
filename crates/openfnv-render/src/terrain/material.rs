//! Near-terrain material with up to sixteen blended landscape textures.

use bevy::asset::{UntypedAssetId, VisitAssetDependencies};
use bevy::ecs::system::{SystemParam, SystemParamItem};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
    BufferInitDescriptor, BufferUsages, SamplerBindingType, ShaderStages, TextureSampleType,
    TextureViewDimension, UnpreparedBindingResource,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::{FallbackImage, GpuImage};

use crate::bind_group_layout::{sampler_entry, texture_entry, uniform_entry};
use crate::scene::assets::to_bevy_direction;
use crate::sky::SkyLook;
use crate::sky::dome::material::*;

/// Maximum number of landscape layers sampled by the terrain material.
const TERRAIN_LAYER_COUNT: usize = 16;

/// The compiled near-terrain vertex and fragment shader.
const TERRAIN_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x8D42_6A19_3F71_4C28_B615_9E0D_2F74_AC83),
    PhantomData,
);

/// First per-vertex terrain weight channel.
pub(crate) const ATTRIBUTE_TERRAIN_WEIGHTS_0: MeshVertexAttribute =
    MeshVertexAttribute::new("TerrainWeights0", 991_214_001, VertexFormat::Float32x4);

/// Second per-vertex terrain weight channel.
pub(crate) const ATTRIBUTE_TERRAIN_WEIGHTS_1: MeshVertexAttribute =
    MeshVertexAttribute::new("TerrainWeights1", 991_214_002, VertexFormat::Float32x4);

/// Third per-vertex terrain weight channel.
pub(crate) const ATTRIBUTE_TERRAIN_WEIGHTS_2: MeshVertexAttribute =
    MeshVertexAttribute::new("TerrainWeights2", 991_214_003, VertexFormat::Float32x4);

/// Fourth per-vertex terrain weight channel.
pub(crate) const ATTRIBUTE_TERRAIN_WEIGHTS_3: MeshVertexAttribute =
    MeshVertexAttribute::new("TerrainWeights3", 991_214_004, VertexFormat::Float32x4);

/// Per-frame terrain lighting inputs.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub(crate) struct TerrainUniform {
    /// Ambient light as normalized linear channels.
    pub(crate) ambient: Vec4,

    /// Directional sunlight as normalized linear channels.
    pub(crate) sunlight: Vec4,

    /// Unit direction toward the sun in Bevy world axes; `w` is unused.
    pub(crate) sun_direction: Vec4,
}

impl TerrainUniform {
    /// Builds the lighting uniform from the active sky look.
    #[must_use]
    pub(crate) fn from_look(look: &SkyLook) -> Self {
        let ambient = look.sky.ambient;
        let sunlight = look.sunlight();
        let sun_direction = to_bevy_direction(look.sun_look.light);

        Self {
            ambient: crate::math::vec4_rgb(ambient.red, ambient.green, ambient.blue),
            sunlight: crate::math::vec4_rgb(sunlight.red, sunlight.green, sunlight.blue),
            sun_direction: crate::math::vec4_xyz(sun_direction.x, sun_direction.y, sun_direction.z),
        }
    }
}

/// One quadrant's landscape texture handles in shader binding order.
#[derive(Debug, Clone, Default)]
struct TerrainLayerSet {
    /// Texture handles indexed by layer slot, with unused slots empty.
    layers: Vec<Option<Handle<Image>>>,
}

impl TerrainLayerSet {
    /// Builds the fixed-size layer set from the first sixteen input layers.
    fn from_layers(layers: &[Option<Handle<Image>>]) -> Self {
        let mut stored = Vec::with_capacity(TERRAIN_LAYER_COUNT);

        for index in 0..TERRAIN_LAYER_COUNT {
            stored.push(layers.get(index).cloned().flatten());
        }

        Self { layers: stored }
    }

    /// Returns the texture handle bound at one layer slot, if any.
    fn get(&self, index: usize) -> Option<&Handle<Image>> {
        self.layers.get(index).and_then(Option::as_ref)
    }
}

impl VisitAssetDependencies for TerrainLayerSet {
    fn visit_dependencies(&self, visit: &mut impl FnMut(UntypedAssetId)) {
        for handle in self.layers.iter().flatten() {
            handle.visit_dependencies(visit);
        }
    }
}

/// Material carrying one blended landscape quadrant's texture layers.
#[derive(Asset, TypePath, Debug, Clone)]
pub(crate) struct TerrainMaterial {
    /// Ambient and sunlight inputs.
    uniform: TerrainUniform,

    /// Landscape diffuse texture handles in shader binding order.
    #[dependency]
    layers: TerrainLayerSet,
}

impl TerrainMaterial {
    /// Builds a material with the current frame's lighting inputs.
    #[must_use]
    pub(crate) fn with_uniform(layers: &[Option<Handle<Image>>], uniform: TerrainUniform) -> Self {
        Self {
            uniform,
            layers: TerrainLayerSet::from_layers(layers),
        }
    }

    /// Replaces the lighting uniform when its values changed.
    pub(crate) fn set_uniform(&mut self, uniform: TerrainUniform) {
        self.uniform = uniform;
    }

    /// Returns the current lighting uniform for change detection and tests.
    #[must_use]
    pub(crate) fn uniform(&self) -> TerrainUniform {
        self.uniform
    }
}

/// System parameters used while building terrain material bind groups.
#[derive(SystemParam)]
pub(crate) struct TerrainBindGroupParam<'w> {
    /// Render assets for texture lookup.
    images: Res<'w, RenderAssets<GpuImage>>,

    /// Fallback white textures and samplers.
    fallback_image: Res<'w, FallbackImage>,

    /// Shader buffer assets used by the bind group resource lookup.
    storage_buffers: Res<'w, RenderAssets<GpuShaderBuffer>>,
}

impl AsBindGroup for TerrainMaterial {
    type Data = ();

    type Param = TerrainBindGroupParam<'static>;

    fn label() -> &'static str {
        "TerrainMaterial"
    }

    fn build_bind_group(
        &self,
        _layout: &BindGroupLayout,
        render_device: &RenderDevice,
        param: &mut SystemParamItem<'_, '_, Self::Param>,
        _force_no_bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        let images = &param.images;
        let fallback_image = &param.fallback_image;
        let _storage_buffers = &param.storage_buffers;
        let mut buffer = bevy::render::render_resource::encase::UniformBuffer::new(Vec::new());
        buffer
            .write(&self.uniform)
            .expect("terrain uniform fits its fixed shader layout");
        output.binding_resources.push((
            0,
            UnpreparedBindingResource::Buffer(render_device.create_buffer_with_data(
                &BufferInitDescriptor {
                    label: None,
                    usage: BufferUsages::UNIFORM,
                    contents: buffer.as_ref(),
                },
            )),
        ));

        let fallback = &fallback_image.d2;

        for layer_index in 0..TERRAIN_LAYER_COUNT {
            let texture_binding = (layer_index * 2 + 1) as u32;
            let sampler_binding = texture_binding + 1;
            let handle = self.layers.get(layer_index);
            let texture_view = match handle {
                Some(handle) => images
                    .get(handle)
                    .ok_or(AsBindGroupError::RetryNextUpdate)?
                    .texture_view
                    .clone(),
                None => fallback.texture_view.clone(),
            };

            output.binding_resources.push((
                texture_binding,
                UnpreparedBindingResource::TextureView(TextureViewDimension::D2, texture_view),
            ));

            let sampler = match handle {
                Some(handle) => {
                    let image = images
                        .get(handle)
                        .ok_or(AsBindGroupError::RetryNextUpdate)?;
                    let Some(sample_type) = image
                        .texture_descriptor
                        .format
                        .sample_type(None, Some(render_device.features()))
                    else {
                        return Err(AsBindGroupError::InvalidSamplerType(
                            sampler_binding,
                            "None".to_string(),
                            "Float { filterable: true }".to_string(),
                        ));
                    };

                    if !matches!(sample_type, TextureSampleType::Float { filterable: true }) {
                        return Err(AsBindGroupError::InvalidSamplerType(
                            sampler_binding,
                            format!("{sample_type:?}"),
                            "Float { filterable: true }".to_string(),
                        ));
                    }

                    image.sampler.clone()
                }
                None => fallback.sampler.clone(),
            };

            output.binding_resources.push((
                sampler_binding,
                UnpreparedBindingResource::Sampler(SamplerBindingType::Filtering, sampler),
            ));
        }

        Ok(())
    }

    fn bind_group_data(&self) -> Self::Data {}

    fn bind_group_layout_entries(
        render_device: &RenderDevice,
        _force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry> {
        let _ = render_device;
        let visibility = ShaderStages::FRAGMENT | ShaderStages::VERTEX | ShaderStages::COMPUTE;
        let mut entries = vec![uniform_entry(
            0,
            visibility,
            Some(<TerrainUniform as ShaderType>::min_size()),
        )];

        for layer_index in 0..TERRAIN_LAYER_COUNT {
            let texture_binding = (layer_index * 2 + 1) as u32;
            let sampler_binding = texture_binding + 1;

            entries.push(texture_entry(texture_binding, visibility));
            entries.push(sampler_entry(sampler_binding, visibility));
        }

        entries
    }
}

/// Selects opaque terrain drawing.
fn terrain_alpha(_material: &TerrainMaterial) -> AlphaMode {
    AlphaMode::Opaque
}

/// Returns zero depth bias for near terrain.
fn terrain_bias(_material: &TerrainMaterial) -> f32 {
    0.0
}

sky_material_layout_impl!(
    TerrainMaterial,
    TERRAIN_SHADER_HANDLE.into(),
    TERRAIN_SHADER_HANDLE,
    terrain_alpha,
    terrain_bias,
    [
        Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
        Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
        Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
        ATTRIBUTE_TERRAIN_WEIGHTS_0.at_shader_location(3),
        ATTRIBUTE_TERRAIN_WEIGHTS_1.at_shader_location(4),
        ATTRIBUTE_TERRAIN_WEIGHTS_2.at_shader_location(5),
        ATTRIBUTE_TERRAIN_WEIGHTS_3.at_shader_location(6),
        Mesh::ATTRIBUTE_COLOR.at_shader_location(7),
    ]
);

/// Registers the near-terrain material and its shader.
pub(crate) struct TerrainMaterialPlugin;

impl Plugin for TerrainMaterialPlugin {
    fn build(&self, app: &mut App) {
        register_material_plugin!(app, TerrainMaterial, TERRAIN_SHADER_HANDLE, "terrain.wesl");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_material_binds_the_terrain_shader() {
        let vertex = TerrainMaterial::vertex_shader();
        let fragment = TerrainMaterial::fragment_shader();

        assert!(matches!(
            vertex,
            ShaderRef::Handle(handle) if handle.id() == TERRAIN_SHADER_HANDLE.id()
        ));
        assert!(matches!(
            fragment,
            ShaderRef::Handle(handle) if handle.id() == TERRAIN_SHADER_HANDLE.id()
        ));
    }

    #[test]
    fn terrain_material_carries_sixteen_layer_bindings() {
        let source = include_str!("terrain.wesl");
        assert!(source.contains("@binding(31) var tex15"));
        assert!(source.contains("@binding(32) var samp15"));
        assert!(source.contains("textureSampleGrad(tex15, samp15, uv, dx, dy)"));
        assert!(source.contains("weights[15]"));
    }

    #[test]
    fn terrain_material_updates_lighting_uniform() {
        let mut material =
            TerrainMaterial::with_uniform(&[], TerrainUniform::from_look(&SkyLook::neutral()));
        let mut look = SkyLook::neutral();

        look.sun_look.light = openfnv_core::Direction::z_axis();

        let uniform = TerrainUniform::from_look(&look);

        material.set_uniform(uniform);

        assert_eq!(material.uniform(), uniform);
    }

    #[test]
    fn terrain_uniform_converts_game_sun_direction_to_bevy_axes() {
        let mut look = SkyLook::neutral();

        look.sun_look.light = openfnv_core::Direction::new(1.0, 2.0, 3.0);

        let uniform = TerrainUniform::from_look(&look);

        assert_eq!(uniform.sun_direction.x, 1.0);
        assert_eq!(uniform.sun_direction.y, 3.0);
        assert_eq!(uniform.sun_direction.z, -2.0);
        assert_eq!(uniform.ambient.x, look.sky.ambient.red);
        assert_eq!(uniform.sunlight.x, look.sunlight().red);
    }
}
