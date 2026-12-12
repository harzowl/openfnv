//! NIF materials to Bevy `StandardMaterial` values.

use bevy::prelude::*;
use bevy::render::render_resource::{Face, TextureFormat};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::nif::{AlphaMode as NifAlphaMode, CullMode, NifMaterial};

use super::image::TextureUse;
use super::{AssetConversion, MaterialCacheKey};

/// The alpha threshold is stored as a byte.
const ALPHA_THRESHOLD_MAX: f32 = 255.0;

/// Reflectance when the shader enables specular but its normal map has no
/// alpha mask (BC1). This is the median mask of the retail normal maps.
const UNMASKED_SPECULAR: f32 = 35.0 / 255.0;

/// Highest reflectance for an authored specular mask.
///
/// The normal-map mask is applied on top of this, so a mask of 0.5 reaches
/// about 1% F0 instead of the 4% that a 2.0 reflectance would give. Dry
/// Mojave rock and plaster carry low masks; without this cap Bevy's GGX lobe
/// turns them into wet-looking shards under the low sun.
const MAX_MASKED_REFLECTANCE: f32 = 0.38;

/// Roughness a dry surface gets when its specular mask is nearly empty.
const DRY_ROUGHNESS: f32 = 0.94;

/// Mask range where authored specular takes over from the dry estimate.
const DRY_MASK: (f32, f32) = (0.10, 0.85);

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

impl SurfaceState {
    /// Returns whether a shape with this surface may cast a sun shadow.
    ///
    /// The shadow pass has no colour output, so a blended material would cast
    /// an opaque rectangle for every transparent pixel. Editor-only billboards,
    /// sign imposters, and glass would otherwise throw shadows from geometry
    /// that is not visible in the game.
    #[must_use]
    pub fn casts_shadow(&self) -> bool {
        matches!(self.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_))
    }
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
        let mask_mean = material
            .normal_texture
            .as_deref()
            .and_then(|path| AssetPath::texture(path).ok())
            .and_then(|path| self.normal_mask_mean(&path, source));
        let (reflectance, specular_texture) =
            specular(material, normal_map_texture.as_ref(), images);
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
        let mask_mean = specular_texture.as_ref().and(mask_mean);
        let standard = StandardMaterial {
            base_color: Color::linear_rgba(1.0, 1.0, 1.0, material.alpha.clamp(0.0, 1.0)),
            base_color_texture,
            normal_map_texture,
            emissive_texture,
            emissive: emissive(material),
            depth_map,
            metallic: 0.0,
            perceptual_roughness: roughness(material.glossiness, mask_mean),
            reflectance,
            specular_texture,
            specular_tint: Color::WHITE,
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

    /// Loads one texture path for a generated mesh.
    pub fn texture(
        &mut self,
        path: &str,
        source: &AssetSource,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        self.material_texture(Some(path), TextureUse::Colour, source, images)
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

/// Converts a Blinn-Phong gloss exponent to Bevy perceptual roughness.
///
/// The NIF stores a specular exponent. Beckmann's slope is
/// `sqrt(2 / (exponent + 2))`, and Bevy's perceptual roughness is the square
/// root of that slope.
///
/// A nearly empty specular mask marks a dry surface: the original's tight
/// Blinn-Phong glint does not survive a GGX lobe, which spreads a weak mask
/// into a broad wet sheen. Fold low masks into a rough surface instead.
fn roughness(glossiness: f32, mask_mean: Option<f32>) -> f32 {
    let base = (2.0 / (glossiness.max(0.0) + 2.0)).sqrt().sqrt();
    let Some(mask) = mask_mean else {
        return base;
    };

    let blend = smoothstep(DRY_MASK.0, DRY_MASK.1, mask);
    base.max(DRY_ROUGHNESS + (base - DRY_ROUGHNESS) * blend)
}

/// Returns the reflectance and optional specular mask for a material.
///
/// The shader's Specular flag enables the response. The strength comes from
/// the normal map's alpha channel, which the game stores as a specular mask.
/// A BC1 normal map has no alpha and uses the median mask instead.
fn specular(
    material: &NifMaterial,
    normal_map: Option<&Handle<Image>>,
    images: &Assets<Image>,
) -> (f32, Option<Handle<Image>>) {
    if !material.specular_enabled {
        return (0.0, None);
    }

    let Some(normal_map) = normal_map else {
        return (0.3, None);
    };

    let masked = images
        .get(normal_map)
        .is_none_or(|image| has_alpha(image.texture_descriptor.format));

    if masked {
        // The alpha mask scales this, so the cap keeps a full mask subtle.
        (MAX_MASKED_REFLECTANCE, Some(normal_map.clone()))
    } else {
        (UNMASKED_SPECULAR, None)
    }
}

/// Hermite interpolation from zero at `edge0` to one at `edge1`.
fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns whether a texture format stores an alpha channel.
fn has_alpha(format: TextureFormat) -> bool {
    !matches!(
        format,
        TextureFormat::Bc1RgbaUnorm | TextureFormat::Bc1RgbaUnormSrgb
    )
}

/// Multiplies the emissive colour by its material multiplier.
fn emissive(material: &NifMaterial) -> LinearRgba {
    let colour = material.emissive_color;
    let scale = material.emissive_multiplier;

    LinearRgba::rgb(colour.x * scale, colour.y * scale, colour.z * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glossiness_maps_to_a_blinn_phong_roughness() {
        assert!((roughness(10.0, None) - 0.639).abs() < 0.001);
        assert!((roughness(50.0, None) - 0.443).abs() < 0.001);
    }

    #[test]
    fn a_nearly_empty_specular_mask_reads_as_dry() {
        // A canyon rock: gloss 67 with a mean mask of 0.09.
        assert!((roughness(67.0, Some(0.09)) - DRY_ROUGHNESS).abs() < 0.001);
        // A well-authored mask keeps the exponent's highlight size.
        assert!((roughness(50.0, Some(0.9)) - roughness(50.0, None)).abs() < 0.001);
    }

    #[test]
    fn blended_surfaces_do_not_cast_shadows() {
        let mut surface = SurfaceState::default();
        assert!(surface.casts_shadow());

        surface.alpha_mode = AlphaMode::Mask(0.5);
        assert!(surface.casts_shadow());

        surface.alpha_mode = AlphaMode::Blend;
        assert!(!surface.casts_shadow());

        surface.alpha_mode = AlphaMode::Premultiplied;
        assert!(!surface.casts_shadow());
    }

    #[test]
    fn bc1_normal_maps_have_no_specular_mask() {
        assert!(!has_alpha(TextureFormat::Bc1RgbaUnorm));
        assert!(!has_alpha(TextureFormat::Bc1RgbaUnormSrgb));
        assert!(has_alpha(TextureFormat::Bc3RgbaUnorm));
        assert!(has_alpha(TextureFormat::Rgba8Unorm));
    }
}
