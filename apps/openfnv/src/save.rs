//! Minimal own-format quick save for the slice.
//!
//! This is the Phase 4 round-trip probe, not the final save model. It stores
//! the player transform and target cell with a magic and schema version so a
//! later format can replace it without ambiguity.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use bevy::prelude::*;
use openfnv_engine::{GamePhysics, OpenFnvDataDirectory};
use openfnv_game::{CellTarget, Player};

/// Save file magic.
const MAGIC: &[u8; 8] = b"OPENFNV1";

/// Save schema version.
const VERSION: u32 = 1;

/// Quick-save file name under the OpenFNV data directory.
const SAVE_DIRECTORY: &str = "saves";

/// Quick-save file name.
const SAVE_FILE: &str = "quicksave.ofsave";

/// The slice state carried by the probe.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveState {
    /// Capsule centre in game units.
    pub position: Vec3,

    /// Yaw around world Y, in radians.
    pub yaw: f32,

    /// Pitch around the local X axis, in radians.
    pub pitch: f32,

    /// Worldspace editor ID.
    pub worldspace: String,

    /// Cell editor ID.
    pub cell: String,
}

/// Registers quick save and load input.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, quick_save_or_load);
    }
}

/// Saves on `F6` and loads on `F9`.
fn quick_save_or_load(
    keys: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut Player>,
    mut target: ResMut<CellTarget>,
    mut physics: ResMut<GamePhysics>,
    data: Option<Res<OpenFnvDataDirectory>>,
) {
    if keys.just_pressed(KeyCode::F6) {
        save(&players, &target, data.as_deref());
    }

    if keys.just_pressed(KeyCode::F9) {
        load(&mut players, &mut target, &mut physics, data.as_deref());
    }
}

/// Writes the current slice state.
fn save(players: &Query<&mut Player>, target: &CellTarget, data: Option<&OpenFnvDataDirectory>) {
    let Ok(player) = players.single() else {
        return;
    };
    let Some(path) = save_path(data) else {
        warn!("quicksave: no OpenFNV data directory");
        return;
    };
    let state = SaveState {
        position: player.position,
        yaw: player.yaw,
        pitch: player.pitch,
        worldspace: target.worldspace.clone(),
        cell: target.cell.clone(),
    };

    match encode(&state).and_then(|bytes| write_atomic(&path, &bytes)) {
        Ok(()) => info!("quicksave written"),
        Err(error) => warn!("quicksave failed: {error:#}"),
    }
}

/// Loads the saved slice state and restores the player.
fn load(
    players: &mut Query<&mut Player>,
    target: &mut CellTarget,
    physics: &mut GamePhysics,
    data: Option<&OpenFnvDataDirectory>,
) {
    let Some(path) = save_path(data) else {
        warn!("quickload: no OpenFNV data directory");
        return;
    };

    if !path.exists() {
        info!("quickload: no quicksave");
        return;
    }

    let state = match std::fs::read(&path)
        .with_context(|| "read quicksave")
        .and_then(|bytes| decode(&bytes))
    {
        Ok(state) => state,
        Err(error) => {
            warn!("quickload failed: {error:#}");
            return;
        }
    };

    if target.worldspace != state.worldspace || target.cell != state.cell {
        target.worldspace = state.worldspace.clone();
        target.cell = state.cell.clone();
    }

    let Ok(mut player) = players.single_mut() else {
        return;
    };
    player.position = state.position;
    player.yaw = state.yaw;
    player.pitch = state.pitch;
    player.vertical_velocity = 0.0;
    player.grounded = false;
    physics.teleport_character(player.body, player.collider, state.position);
    info!("quicksave loaded");
}

/// Returns the quick-save path under the OpenFNV data directory.
fn save_path(data: Option<&OpenFnvDataDirectory>) -> Option<PathBuf> {
    data.map(|data| data.path.join(SAVE_DIRECTORY).join(SAVE_FILE))
}

/// Encodes the probe state.
fn encode(state: &SaveState) -> Result<Vec<u8>> {
    let worldspace = state.worldspace.as_bytes();
    let cell = state.cell.as_bytes();
    let worldspace_len = u16::try_from(worldspace.len()).context("worldspace ID is too long")?;
    let cell_len = u16::try_from(cell.len()).context("cell ID is too long")?;
    let mut bytes = Vec::with_capacity(40 + worldspace.len() + cell.len());

    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());

    for value in [
        state.position.x,
        state.position.y,
        state.position.z,
        state.yaw,
        state.pitch,
    ] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes.extend_from_slice(&worldspace_len.to_le_bytes());
    bytes.extend_from_slice(worldspace);
    bytes.extend_from_slice(&cell_len.to_le_bytes());
    bytes.extend_from_slice(cell);

    Ok(bytes)
}

/// Decodes the probe state.
fn decode(bytes: &[u8]) -> Result<SaveState> {
    let mut cursor = Cursor::new(bytes);

    if cursor.take(MAGIC.len())? != MAGIC {
        bail!("not an OpenFNV save");
    }

    let version = cursor.u32()?;

    if version != VERSION {
        bail!("unsupported save version {version}");
    }

    let position = Vec3::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
    let yaw = cursor.f32()?;
    let pitch = cursor.f32()?;
    let worldspace = cursor.string()?;
    let cell = cursor.string()?;

    if !position.is_finite() || !yaw.is_finite() || !pitch.is_finite() {
        bail!("save contains a non-finite transform");
    }

    Ok(SaveState {
        position,
        yaw,
        pitch,
        worldspace,
        cell,
    })
}

/// Writes bytes through a temporary file and renames it into place.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let directory = path.parent().context("save path has no parent")?;
    std::fs::create_dir_all(directory).with_context(|| "create save directory")?;

    let temporary = path.with_extension("tmp");

    {
        let mut file = File::create(&temporary).with_context(|| "create temporary save")?;
        file.write_all(bytes)
            .with_context(|| "write temporary save")?;
        file.sync_all().with_context(|| "flush temporary save")?;
    }

    std::fs::rename(&temporary, path).with_context(|| "replace save")?;

    Ok(())
}

/// A bounds-checked reader for the probe header.
struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .context("save offset overflow")?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .context("save is truncated")?;
        self.offset = end;

        Ok(slice)
    }

    fn u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;
        let array: [u8; 4] = bytes.try_into().context("save integer is truncated")?;

        Ok(u32::from_le_bytes(array))
    }

    fn u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        let array: [u8; 2] = bytes.try_into().context("save integer is truncated")?;

        Ok(u16::from_le_bytes(array))
    }

    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn string(&mut self) -> Result<String> {
        let len = usize::from(self.u16()?);
        let bytes = self.take(len)?;

        String::from_utf8(bytes.to_vec()).context("save string is not UTF-8")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SaveState {
        SaveState {
            position: Vec3::new(1.0, 2.0, 3.0),
            yaw: 0.5,
            pitch: -0.25,
            worldspace: "WastelandNV".to_string(),
            cell: "Goodsprings".to_string(),
        }
    }

    #[test]
    fn probe_state_round_trips() {
        let encoded = encode(&state()).expect("encode");
        let decoded = decode(&encoded).expect("decode");

        assert_eq!(decoded, state());
    }

    #[test]
    fn a_foreign_file_is_rejected() {
        assert!(decode(b"NOTASAVE").is_err());
    }

    #[test]
    fn a_truncated_file_is_rejected() {
        let encoded = encode(&state()).expect("encode");

        assert!(decode(&encoded[..encoded.len() - 1]).is_err());
    }
}
