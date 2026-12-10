//! NIF materials to Bevy `StandardMaterial` values.

use bevy::prelude::*;
use bevy::render::render_resource::Face;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::nif::{AlphaMode as NifAlphaMode, CullMode, NifMaterial};

use super::image::TextureUse;
use super::{AssetConversion, MaterialCacheKey};

/// The highest glossiness value in the Gamebryo scale.
const MAX_GLOSSINESS: f32 = 100.0;

/// The alpha threshold is stored as a byte.
const ALPHA_THRESHOLD_MAX: f32 = 255.0;

/// Highest reflectance passed to Bevy.
///
/// Bevy maps 0.5 to about 4% F0, the normal dielectric response. The NIF
/// specular colour is a strength, not a mirror reflectance; feeding a white
/// colour straight in gives 16% and makes flat roofs look wet.
const MAX_REFLECTANCE: f32 = 0.5;

/// Shader flag 2 bit 19 marks premultiplied alpha.
const SHADER_FLAG_2_PREMULTIPLIED_ALPHA: u32 = 0x0008_0000;

/// Material state that `StandardMaterial` cannot express directly.
///
/// Bevy derives depth write from the alpha mode, so the original depth bits
/// stay here for a later custom material instead of being guessed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceState {
    /// How the base-colour alpha is applied.
    pub alpha_mode: AlphaMode,

    /// Back-face culling.
    pub cull_mode: Option<Face>,

    /// Whether the depth test was enabled in the IR.
    pub depth_test: bool,

    /// Whether depth writes were enabled in the IR.
    pub depth_write: bool,

    /// Whether the material uses the no-lighting shader.
    pub unlit: bool,
}

impl Default for SurfaceState {
    fn default() -> Self {
        Self {
            alpha_mode: AlphaMode::Opaque,
            cull_mode: Some(Face::Back),
            depth_test: true,
            depth_write: true,
            unlit: false,
        }
    }
}

/// A converted material handle and the state kept outside `StandardMaterial`.
#[derive(Debug, Clone)]
pub struct ConvertedMaterial {
    /// The shared Bevy material.
    pub handle: Handle<StandardMaterial>,

    /// Alpha, culling, depth, and unlit state from the IR.
    pub surface: SurfaceState,
}

impl AssetConversion {
    /// Returns a cached material, converting it on the first reference.
    pub(super) fn material_handle(
        &mut self,
        key: MaterialCacheKey,
        material: &NifMaterial,
        source: &AssetSource,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> ConvertedMaterial {
        if let Some(converted) = self.materials.get(&key) {
            return converted.clone();
        }

        let converted = tracing::debug_span!("build_material", path = %key.path)
            .in_scope(|| self.build_material(material, source, images, materials));
        self.materials.insert(key, converted.clone());

        converted
    }

    /// Converts one IR material into a Bevy material.
    ///
    /// `StandardMaterial` has no environment or reflection map slot, so the
    /// environment and mask paths stay in the IR for a later custom material.
    fn build_material(
        &mut self,
        material: &NifMaterial,
        source: &AssetSource,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> ConvertedMaterial {
        let base_color_texture = self.material_texture(
            material.base_texture.as_deref(),
            TextureUse::Colour,
            source,
            images,
        );
        let normal_map_texture = self.material_texture(
            material.normal_texture.as_deref(),
            TextureUse::NormalGloss,
            source,
            images,
        );
        let emissive_texture = self.material_texture(
            material.glow_texture.as_deref(),
            TextureUse::Glow,
            source,
            images,
        );
        let depth_map = self.material_texture(
            material.height_texture.as_deref(),
            TextureUse::Height,
            source,
            images,
        );

        let alpha_mode = alpha_mode(material);
        let cull_mode = cull_mode(material.cull_mode);
        let standard = StandardMaterial {
            base_color: Color::linear_rgba(1.0, 1.0, 1.0, material.alpha.clamp(0.0, 1.0)),
            base_color_texture,
            normal_map_texture,
            emissive_texture,
            emissive: emissive(material),
            depth_map,
            metallic: 0.0,
            perceptual_roughness: roughness(material.glossiness),
            reflectance: reflectance(material),
            specular_tint: color(material.specular_color),
            alpha_mode,
            cull_mode,
            double_sided: cull_mode.is_none(),
            unlit: material.unlit,
            ..default()
        };

        ConvertedMaterial {
            handle: materials.add(standard),
            surface: SurfaceState {
                alpha_mode,
                cull_mode,
                depth_test: material.depth_state.test,
                depth_write: material.depth_state.write,
                unlit: material.unlit,
            },
        }
    }

    /// Resolves an IR texture path and caches the decoded image.
    fn material_texture(
        &mut self,
        path: Option<&str>,
        use_kind: TextureUse,
        source: &AssetSource,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        let path = path?;
        let path = match AssetPath::texture(path) {
            Ok(path) => path,
            Err(error) => {
                warn!(texture = path, %error, "texture path is invalid");
                return None;
            }
        };

        self.texture_handle(&path, use_kind, source, images)
    }

    /// Returns the neutral material shared by shapes without properties.
    pub(super) fn fallback_material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
    ) -> ConvertedMaterial {
        let handle = self
            .fallback_material
            .get_or_insert_with(|| materials.add(StandardMaterial::default()))
            .clone();

        ConvertedMaterial {
            handle,
            surface: SurfaceState::default(),
        }
    }
}

/// Maps the IR alpha classification to Bevy.
fn alpha_mode(material: &NifMaterial) -> AlphaMode {
    match material.alpha_state.mode() {
        NifAlphaMode::Opaque => AlphaMode::Opaque,
        NifAlphaMode::Mask { threshold } => {
            AlphaMode::Mask(f32::from(threshold) / ALPHA_THRESHOLD_MAX)
        }
        NifAlphaMode::Blend => {
            if material.shader_flags_2 & SHADER_FLAG_2_PREMULTIPLIED_ALPHA != 0 {
                AlphaMode::Premultiplied
            } else {
                AlphaMode::Blend
            }
        }
    }
}

/// Maps the IR culling mode to Bevy's optional face.
fn cull_mode(mode: CullMode) -> Option<Face> {
    match mode {
        CullMode::Back => Some(Face::Back),
        CullMode::Front => Some(Face::Front),
        CullMode::None => None,
    }
}

/// Approximates metallic-roughness roughness from the glossiness value.
fn roughness(glossiness: f32) -> f32 {
    1.0 - (glossiness / MAX_GLOSSINESS).clamp(0.0, 1.0)
}

/// Approximates reflectance from the specular colour and enable flag.
fn reflectance(material: &NifMaterial) -> f32 {
    if !material.specular_enabled {
        return 0.0;
    }

    let colour = material.specular_color;

    MAX_REFLECTANCE * ((colour.x + colour.y + colour.z) / 3.0).clamp(0.0, 1.0)
}

/// Converts an IR colour to a Bevy colour.
fn color(colour: NifVector3) -> Color {
    Color::linear_rgba(colour.x, colour.y, colour.z, 1.0)
}

/// Multiplies the emissive colour by its material multiplier.
fn emissive(material: &NifMaterial) -> LinearRgba {
    let colour = material.emissive_color;
    let scale = material.emissive_multiplier;

    LinearRgba::rgb(colour.x * scale, colour.y * scale, colour.z * scale)
}
