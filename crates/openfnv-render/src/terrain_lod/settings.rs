//! Retail terrain LOD settings files and path helpers.

use openfnv_assets::AssetSource;
use openfnv_world::{FormHandle, World};

use super::tree::LodNodeKey;

/// Bytes in one `.DLODSettings` file.
const DLOD_SETTINGS_BYTES: usize = 24;

/// Largest terrain LOD level accepted from a settings file.
///
/// Retail files top out at a 128-cell root; capping the level bounds the
/// quadtree depth and derived work on malformed files.
pub(crate) const MAX_LOD_LEVEL: u32 = 128;

/// Parent worldspace flag bit for inheriting terrain LOD.
const PARENT_LOD_FLAG: u16 = 1 << 1;

/// Default split-distance multiplier matching the retail VeryHigh profile.
pub(crate) const DEFAULT_SPLIT_DISTANCE_MULT: f32 = 1.5;

/// Default start morph-distance multiplier from `[TerrainManager]`.
///
/// The retail engine's built-in value is 0.7; the setting is absent from the
/// shipped INI files.
pub(crate) const MORPH_START_DISTANCE_MULT: f32 = 0.7;

/// Default end morph-distance multiplier from `[TerrainManager]`.
///
/// The retail engine's built-in value is 0.65; the setting is absent from the
/// shipped INI files.
pub(crate) const MORPH_END_DISTANCE_MULT: f32 = 0.65;

/// Default terrain LOD texture fade time in milliseconds (`uTerrainTextureFadeTime`).
pub(crate) const TEXTURE_FADE_MILLIS: f32 = 1000.0;

/// Default terrain LOD vertex drop inside the loaded high-detail range.
///
/// `fLODLandDropAmount` is 230.0 in Fallout_default.ini and arrives in the
/// distant-land shader as `GeomorphParams.y`.
pub(crate) const LOD_LAND_DROP_AMOUNT: f32 = 230.0;

/// How far inside the loaded cell range the high-detail drop stops, in world
/// units.
///
/// The retail `HighDetailRange` recording at Goodsprings measured 10225 units
/// each way for five loaded cells, 15 units less than half the loaded range.
pub(crate) const HIGH_DETAIL_INSET: f32 = 15.0;

/// Archive path of the shared distant-land noise map.
pub(crate) const LOD_NOISE_TEXTURE: &str = "textures\\effects\\noisemap.dds";

/// Decoded values from a worldspace's `.DLODSettings` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DlodSettings {
    /// Smallest LOD level with geometry.
    pub(crate) min_level: u32,

    /// Largest LOD level with geometry.
    pub(crate) max_level: u32,

    /// LOD tree root level in cells.
    pub(crate) root_level: u32,

    /// South-west root cell X.
    pub(crate) min_x: i16,

    /// South-west root cell Y.
    pub(crate) min_y: i16,

    /// North-east valid cell X.
    pub(crate) max_x: i16,

    /// North-east valid cell Y.
    pub(crate) max_y: i16,

    /// Object-block LOD level; kept for parity diagnostics.
    pub(crate) block_level: u32,
}

impl DlodSettings {
    /// Decodes one `.DLODSettings` payload.
    ///
    /// The file is seven little-endian fields: three `u32` levels, four `i16`
    /// cell bounds and one trailing `u32` block level.
    pub(crate) fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < DLOD_SETTINGS_BYTES {
            return None;
        }

        let min_level = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
        let max_level = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
        let root_level = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        let min_x = i16::from_le_bytes(bytes[12..14].try_into().ok()?);
        let min_y = i16::from_le_bytes(bytes[14..16].try_into().ok()?);
        let max_x = i16::from_le_bytes(bytes[16..18].try_into().ok()?);
        let max_y = i16::from_le_bytes(bytes[18..20].try_into().ok()?);
        let block_level = u32::from_le_bytes(bytes[20..24].try_into().ok()?);

        if min_level == 0
            || max_level < min_level
            || root_level < max_level
            || max_level > MAX_LOD_LEVEL
            || root_level > MAX_LOD_LEVEL
            || block_level > MAX_LOD_LEVEL
        {
            return None;
        }

        Some(Self {
            min_level,
            max_level,
            root_level,
            min_x,
            min_y,
            max_x,
            max_y,
            block_level,
        })
    }

    /// Loads a worldspace's LOD settings from the retail archives.
    pub(crate) fn load(assets: &AssetSource, worldspace_name: &str) -> Option<Self> {
        let path = dlod_settings_path(worldspace_name);
        let bytes = assets.read_archive_path(&path)?;

        Self::parse(&bytes)
    }
}

/// Returns the archive path for one worldspace's LOD settings file.
pub(crate) fn dlod_settings_path(worldspace_name: &str) -> String {
    format!("LODSettings\\{worldspace_name}.DLODSettings")
}

/// Returns the archive model path for one terrain LOD node.
pub(crate) fn lod_model_path(worldspace_name: &str, node: LodNodeKey) -> String {
    format!(
        "Landscape\\LOD\\{worldspace_name}\\{worldspace_name}.Level{}.X{}.Y{}.NIF",
        node.level, node.x, node.y
    )
}

/// Returns the archive model path for one distant-object block.
pub(crate) fn object_block_model_path(
    worldspace_name: &str,
    node: LodNodeKey,
    high: bool,
) -> String {
    let high = if high { ".high" } else { "" };

    format!(
        "Landscape\\LOD\\{worldspace_name}\\blocks\\{worldspace_name}.Level{}{high}.X{}.Y{}.NIF",
        node.level, node.x, node.y
    )
}

/// Resolves the worldspace whose terrain LOD manager owns `worldspace`.
///
/// A worldspace with a parent and the parent LOD-use bit inherits its parent's
/// terrain manager recursively.
pub(crate) fn lod_worldspace(world: &World, mut worldspace: FormHandle) -> FormHandle {
    for _ in 0..16 {
        let Some(data) = world.worldspace_data(worldspace) else {
            return worldspace;
        };
        let Some(parent) = data.parent else {
            return worldspace;
        };

        if data.parent_use_flags & PARENT_LOD_FLAG == 0 {
            return worldspace;
        }

        let Some(parent_form) = world.form(parent) else {
            return worldspace;
        };

        if world.worldspace_data(parent_form).is_none() {
            return worldspace;
        }

        worldspace = parent_form;
    }

    worldspace
}
