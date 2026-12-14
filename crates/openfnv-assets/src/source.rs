//! The game directory and its archives.

use std::path::{Path, PathBuf};

use openfnv_formats_bsa::{Archive, ArchivePath};

use crate::error::{AssetError, Result};

/// The archive that holds models.
const MESHES: &str = "Fallout - Meshes.bsa";

/// The first archive that holds textures.
const TEXTURES: &str = "Fallout - Textures.bsa";

/// The second archive that holds textures.
const TEXTURES2: &str = "Fallout - Textures2.bsa";

/// Open retail data directory with its three archives held for the life of the source.
pub struct AssetSource {
    /// Root the archives and caller-facing paths resolve against.
    data_dir: PathBuf,

    /// Archive that [`Self::read_model`] searches.
    meshes: Archive,

    /// Tried before the secondary archive for texture reads.
    textures: Archive,

    /// Fallback for textures that the primary archive lacks.
    textures2: Archive,
}

impl AssetSource {
    /// Opens the retail archives in a data directory.
    ///
    /// A missing or malformed archive fails the whole open.
    pub fn open(data_dir: impl Into<PathBuf>) -> Result<Self> {
        let data_dir = data_dir.into();

        Ok(Self {
            meshes: open_archive(&data_dir, MESHES)?,
            textures: open_archive(&data_dir, TEXTURES)?,
            textures2: open_archive(&data_dir, TEXTURES2)?,
            data_dir,
        })
    }

    /// Root used for every archive lookup; fixed at construction.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Reads a model path relative to `Data\Meshes`.
    #[must_use]
    pub fn read_model(&self, model: &str) -> Option<Vec<u8>> {
        let normalized = ArchivePath::model(model).ok()?;

        self.meshes.read(&normalized).ok()
    }

    /// Reads a texture path relative to `Data\Textures`.
    #[must_use]
    pub fn read_texture(&self, texture: &str) -> Option<Vec<u8>> {
        let path = ArchivePath::texture(texture).ok()?;

        self.read_archive(&path)
    }

    /// Reads a path that already includes its archive folder.
    ///
    /// Only the two texture archives are searched.
    #[must_use]
    pub fn read_archive_path(&self, path: &str) -> Option<Vec<u8>> {
        let path = ArchivePath::parse(path).ok()?;

        self.read_archive(&path)
    }

    /// Reads a texture from either texture archive.
    fn read_archive(&self, path: &ArchivePath) -> Option<Vec<u8>> {
        self.textures
            .read(path)
            .ok()
            .or_else(|| self.textures2.read(path).ok())
    }
}

/// Opens one archive or reports its name.
fn open_archive(directory: &Path, name: &str) -> Result<Archive> {
    Archive::open(directory.join(name)).map_err(|source| AssetError::Archive {
        name: name.to_string(),
        source,
    })
}
