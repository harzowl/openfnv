//! Near-terrain material with up to sixteen blended landscape textures.

use crate::scene::assets::to_bevy_direction;
use crate::sky::SkyLook;
use crate::sky::dome::material::*;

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

/// Material carrying one blended landscape quadrant's texture layers.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct TerrainMaterial {
    /// Ambient and sunlight inputs.
    #[uniform(0)]
    uniform: TerrainUniform,

    /// First landscape diffuse texture.
    #[texture(1)]
    #[sampler(2)]
    #[dependency]
    first_layer: Option<Handle<Image>>,

    /// Second landscape diffuse texture.
    #[texture(3)]
    #[sampler(4)]
    #[dependency]
    second_layer: Option<Handle<Image>>,

    /// Third landscape diffuse texture.
    #[texture(5)]
    #[sampler(6)]
    #[dependency]
    third_layer: Option<Handle<Image>>,

    /// Fourth landscape diffuse texture.
    #[texture(7)]
    #[sampler(8)]
    #[dependency]
    fourth_layer: Option<Handle<Image>>,

    /// Fifth landscape diffuse texture.
    #[texture(9)]
    #[sampler(10)]
    #[dependency]
    fifth_layer: Option<Handle<Image>>,

    /// Sixth landscape diffuse texture.
    #[texture(11)]
    #[sampler(12)]
    #[dependency]
    sixth_layer: Option<Handle<Image>>,

    /// Seventh landscape diffuse texture.
    #[texture(13)]
    #[sampler(14)]
    #[dependency]
    seventh_layer: Option<Handle<Image>>,

    /// Eighth landscape diffuse texture.
    #[texture(15)]
    #[sampler(16)]
    #[dependency]
    eighth_layer: Option<Handle<Image>>,

    /// Ninth landscape diffuse texture.
    #[texture(17)]
    #[sampler(18)]
    #[dependency]
    ninth_layer: Option<Handle<Image>>,

    /// Tenth landscape diffuse texture.
    #[texture(19)]
    #[sampler(20)]
    #[dependency]
    tenth_layer: Option<Handle<Image>>,

    /// Eleventh landscape diffuse texture.
    #[texture(21)]
    #[sampler(22)]
    #[dependency]
    eleventh_layer: Option<Handle<Image>>,

    /// Twelfth landscape diffuse texture.
    #[texture(23)]
    #[sampler(24)]
    #[dependency]
    twelfth_layer: Option<Handle<Image>>,

    /// Thirteenth landscape diffuse texture.
    #[texture(25)]
    #[sampler(26)]
    #[dependency]
    thirteenth_layer: Option<Handle<Image>>,

    /// Fourteenth landscape diffuse texture.
    #[texture(27)]
    #[sampler(28)]
    #[dependency]
    fourteenth_layer: Option<Handle<Image>>,

    /// Fifteenth landscape diffuse texture.
    #[texture(29)]
    #[sampler(30)]
    #[dependency]
    fifteenth_layer: Option<Handle<Image>>,

    /// Sixteenth landscape diffuse texture.
    #[texture(31)]
    #[sampler(32)]
    #[dependency]
    sixteenth_layer: Option<Handle<Image>>,
}

impl TerrainMaterial {
    /// Builds a material with the current frame's lighting inputs.
    #[must_use]
    pub(crate) fn with_uniform(layers: &[Option<Handle<Image>>], uniform: TerrainUniform) -> Self {
        let layer = |index: usize| layers.get(index).cloned().flatten();

        Self {
            uniform,
            first_layer: layer(0),
            second_layer: layer(1),
            third_layer: layer(2),
            fourth_layer: layer(3),
            fifth_layer: layer(4),
            sixth_layer: layer(5),
            seventh_layer: layer(6),
            eighth_layer: layer(7),
            ninth_layer: layer(8),
            tenth_layer: layer(9),
            eleventh_layer: layer(10),
            twelfth_layer: layer(11),
            thirteenth_layer: layer(12),
            fourteenth_layer: layer(13),
            fifteenth_layer: layer(14),
            sixteenth_layer: layer(15),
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
