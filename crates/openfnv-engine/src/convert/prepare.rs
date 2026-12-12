//! Pure NIF preparation for background tasks.
//!
//! The task pool parses a NIF, builds its meshes, and decodes its material
//! images without touching Bevy asset resources. The main thread only inserts
//! the prepared values into `Assets`, which keeps the per-frame work small.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::dds::DdsImage;
use openfnv_formats::nif::{MeshId, NifFile, NifMaterial, NifScene};
use tracing::warn;

use super::image::TextureUse;
use super::nif::build_mesh;
use super::{AssetConversion, CachedMesh, MeshCacheKey, TextureCacheKey, image_from_dds};

/// Texture entries shared by preparation tasks.
type TextureEntries = Arc<Mutex<HashMap<(AssetPath, TextureUse), Arc<PreparedTexture>>>>;

/// One decoded material texture shared by every prepared NIF.
pub struct PreparedTexture {
    /// The decoded image.
    image: Image,

    /// Mean alpha of a normal map's specular mask.
    normal_mask_mean: Option<f32>,
}

/// Decoded textures shared by concurrent preparation tasks.
#[derive(Clone, Default)]
pub struct PreparedTextures {
    /// Images keyed by path and slot use.
    entries: TextureEntries,
}

impl PreparedTextures {
    /// Returns a decoded texture when another task already loaded it.
    fn get(&self, path: &AssetPath, use_kind: TextureUse) -> Option<Arc<PreparedTexture>> {
        self.entries
            .lock()
            .ok()?
            .get(&(path.clone(), use_kind))
            .cloned()
    }

    /// Stores a decoded texture for later NIFs.
    fn insert(
        &self,
        path: AssetPath,
        use_kind: TextureUse,
        texture: PreparedTexture,
    ) -> Arc<PreparedTexture> {
        let texture = Arc::new(texture);

        if let Ok(mut entries) = self.entries.lock() {
            entries.insert((path, use_kind), Arc::clone(&texture));
        }

        texture
    }
}

/// One prepared mesh and its local bounds.
pub struct PreparedMesh {
    /// Geometry block in the source NIF.
    pub(super) id: MeshId,

    /// Converted mesh.
    pub(super) mesh: Mesh,

    /// Bounds in Bevy space.
    pub(super) bounds: Aabb3d,
}

/// One material texture referenced by a prepared NIF.
pub struct PreparedImage {
    /// Source texture path.
    pub(super) path: AssetPath,

    /// Slot use.
    pub(super) use_kind: TextureUse,

    /// Shared decoded texture.
    pub(super) texture: Arc<PreparedTexture>,
}

/// A NIF parsed and converted without Bevy asset resources.
pub struct PreparedNif {
    /// Source model path.
    pub path: AssetPath,

    /// Parsed NIF.
    pub file: Arc<NifFile>,

    /// Converted meshes.
    pub(super) meshes: Vec<PreparedMesh>,

    /// Material textures.
    pub(super) images: Vec<PreparedImage>,
}

/// Reads and parses one NIF.
pub fn open_nif(source: &AssetSource, path: &AssetPath) -> Option<Arc<NifFile>> {
    let bytes = match source.open(path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            warn!(model = %path, "static model is missing");

            return None;
        }
        Err(error) => {
            warn!(model = %path, %error, "static model could not be read");

            return None;
        }
    };

    match NifFile::parse(bytes.to_vec()) {
        Ok(file) => Some(Arc::new(file)),
        Err(error) => {
            warn!(model = %path, %error, "static model could not be parsed");

            None
        }
    }
}

/// Parses one NIF and builds its meshes and material textures.
pub fn prepare_nif(
    source: &AssetSource,
    path: &AssetPath,
    textures: &PreparedTextures,
) -> Option<PreparedNif> {
    let file = open_nif(source, path)?;
    let scene = file.scene();
    let meshes = prepare_meshes(scene);
    let images = prepare_images(scene, source, textures);

    Some(PreparedNif {
        path: path.clone(),
        file,
        meshes,
        images,
    })
}

/// Builds every mesh in a scene.
fn prepare_meshes(scene: &NifScene) -> Vec<PreparedMesh> {
    let normal_meshes: HashSet<MeshId> = scene
        .shapes
        .values()
        .filter_map(|shape| {
            let material = shape.material.and_then(|id| scene.materials.get(&id))?;

            (material.normal_texture.is_some())
                .then_some(shape.mesh)
                .flatten()
        })
        .collect();
    let mut meshes = Vec::with_capacity(scene.meshes.len());

    for (&id, mesh) in &scene.meshes {
        let (mesh, bounds) = build_mesh(mesh, normal_meshes.contains(&id));
        meshes.push(PreparedMesh { id, mesh, bounds });
    }

    meshes
}

/// Decodes every material texture in a scene.
fn prepare_images(
    scene: &NifScene,
    source: &AssetSource,
    textures: &PreparedTextures,
) -> Vec<PreparedImage> {
    let mut images = Vec::new();
    let mut seen = HashSet::new();

    for material in scene.materials.values() {
        for (texture_path, use_kind) in material_textures(material) {
            if let Some(image) = prepare_image(source, textures, &mut seen, texture_path, use_kind)
            {
                images.push(image);
            }
        }
    }

    images
}

/// Decodes one texture unless this NIF already queued it.
fn prepare_image(
    source: &AssetSource,
    textures: &PreparedTextures,
    seen: &mut HashSet<(AssetPath, TextureUse)>,
    texture_path: &str,
    use_kind: TextureUse,
) -> Option<PreparedImage> {
    let asset_path = AssetPath::texture(texture_path).ok()?;

    if !seen.insert((asset_path.clone(), use_kind)) {
        return None;
    }

    let texture = match textures.get(&asset_path, use_kind) {
        Some(texture) => texture,
        None => {
            let texture = load_texture(source, &asset_path, use_kind)?;

            textures.insert(asset_path.clone(), use_kind, texture)
        }
    };

    Some(PreparedImage {
        path: asset_path,
        use_kind,
        texture,
    })
}

impl PreparedNif {
    /// Applies one prepared mesh or image and returns true when all are applied.
    pub fn apply_next(
        &mut self,
        conversion: &mut AssetConversion,
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
    ) -> bool {
        let _span = tracing::debug_span!("apply_prepared", model = %self.path).entered();

        if let Some(mesh) = self.meshes.pop() {
            conversion.apply_mesh(&self.path, mesh, meshes);

            return self.meshes.is_empty() && self.images.is_empty();
        }

        if let Some(image) = self.images.pop() {
            conversion.apply_image(image, images);

            return self.meshes.is_empty() && self.images.is_empty();
        }

        true
    }
}

impl AssetConversion {
    /// Inserts one prepared mesh.
    fn apply_mesh(&mut self, path: &AssetPath, mesh: PreparedMesh, meshes: &mut Assets<Mesh>) {
        let key = MeshCacheKey {
            path: path.clone(),
            mesh: mesh.id,
        };

        self.meshes.entry(key).or_insert_with(|| CachedMesh {
            handle: meshes.add(mesh.mesh),
            bounds: mesh.bounds,
        });
    }

    /// Inserts one prepared image.
    fn apply_image(&mut self, image: PreparedImage, images: &mut Assets<Image>) {
        let key = TextureCacheKey {
            path: image.path.clone(),
            use_kind: image.use_kind,
        };

        self.textures
            .entry(key)
            .or_insert_with(|| images.add(image.texture.image.clone()));

        if let Some(mean) = image.texture.normal_mask_mean {
            self.normal_masks
                .entry(image.path.clone())
                .or_insert(Some(mean));
        }
    }
}

/// Returns the texture paths and slots used by a material.
fn material_textures(material: &NifMaterial) -> Vec<(&str, TextureUse)> {
    let mut textures = Vec::new();

    if let Some(path) = material.base_texture.as_deref() {
        textures.push((path, TextureUse::Colour));
    }

    if let Some(path) = material.normal_texture.as_deref() {
        textures.push((path, TextureUse::NormalGloss));
    }

    if let Some(path) = material.glow_texture.as_deref() {
        textures.push((path, TextureUse::Glow));
    }

    if let Some(path) = material.height_texture.as_deref() {
        textures.push((path, TextureUse::Height));
    }

    textures
}

/// Reads and decodes one DDS texture.
fn load_texture(
    source: &AssetSource,
    path: &AssetPath,
    use_kind: TextureUse,
) -> Option<PreparedTexture> {
    let bytes = source.open(path).ok().flatten()?;
    let image = DdsImage::parse(&bytes).ok()?;
    let normal_mask_mean = (use_kind == TextureUse::NormalGloss)
        .then(|| image.alpha_mean())
        .flatten();
    let converted = image_from_dds(&image, use_kind)?;

    Some(PreparedTexture {
        image: converted,
        normal_mask_mean,
    })
}
