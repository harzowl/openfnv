//! Landscape material that blends the base texture with six weighted layers.

use bevy::asset::load_internal_asset;
use bevy::asset::uuid::Uuid;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::{Shader, ShaderRef};
use core::marker::PhantomData;

/// The compiled landscape shader.
pub(crate) const TERRAIN_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x7F3A_1C2B_9D4E_5A60_B8C1_2E3F_4A5B_6C7D),
    PhantomData,
);

/// A landscape material: `StandardMaterial` plus the six texture layers.
pub type TerrainMaterial = ExtendedMaterial<StandardMaterial, TerrainExtension>;

/// Per-quadrant landscape layer textures and vertex weights.
///
/// The base texture stays on `StandardMaterial::base_color_texture`. Each of
/// the six additional layers is one `ATXT` entry; their per-vertex weights are
/// stored in two 17x17 textures sampled with the mesh's second UV channel.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct TerrainExtension {
    /// First additional landscape layer.
    #[texture(100)]
    #[sampler(101)]
    #[dependency]
    pub layer0: Option<Handle<Image>>,

    /// Second additional landscape layer.
    #[texture(102)]
    #[sampler(103)]
    #[dependency]
    pub layer1: Option<Handle<Image>>,

    /// Third additional landscape layer.
    #[texture(104)]
    #[sampler(105)]
    #[dependency]
    pub layer2: Option<Handle<Image>>,

    /// Fourth additional landscape layer.
    #[texture(106)]
    #[sampler(107)]
    #[dependency]
    pub layer3: Option<Handle<Image>>,

    /// Fifth additional landscape layer.
    #[texture(108)]
    #[sampler(109)]
    #[dependency]
    pub layer4: Option<Handle<Image>>,

    /// Sixth additional landscape layer.
    #[texture(110)]
    #[sampler(111)]
    #[dependency]
    pub layer5: Option<Handle<Image>>,

    /// Weights for layers 0 to 3 in RGBA.
    #[texture(112)]
    #[sampler(113)]
    #[dependency]
    pub weights_low: Option<Handle<Image>>,

    /// Weights for layers 4 and 5 in the red and green channels.
    #[texture(114)]
    #[sampler(115)]
    #[dependency]
    pub weights_high: Option<Handle<Image>>,

    /// Layer mask and weight-map dimensions.
    #[uniform(116)]
    pub params: TerrainParams,
}

/// Uniform terrain parameters shared by the fragment shader.
#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
#[reflect(Default)]
pub struct TerrainParams {
    /// Bits for the layer textures this patch supplies.
    pub layer_mask: u32,

    /// Distance between two weight texture samples in UV space.
    pub weight_span: f32,

    /// Number of weight texture samples along one side.
    pub weight_samples: f32,

    /// Uniform padding.
    pub padding: f32,
}

impl MaterialExtension for TerrainExtension {
    fn fragment_shader() -> ShaderRef {
        TERRAIN_SHADER_HANDLE.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        TERRAIN_SHADER_HANDLE.into()
    }
}

/// Registers the landscape shader and material.
pub(crate) struct TerrainMaterialPlugin;

impl Plugin for TerrainMaterialPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            TERRAIN_SHADER_HANDLE,
            "terrain.wgsl",
            Shader::from_wgsl
        );
        app.add_plugins(MaterialPlugin::<TerrainMaterial>::default());
    }
}
