//! Session state encoding inside the `.fos` container.
//!
//! The player pose lives in the player reference's location initial data and
//! the location global block. Changed globals store the session clock values.

use openfnv_core::{FormId, Position};
use openfnv_data::{CellGrid, Rotation, Transform};

use crate::container::{ChangeForm, FosFile, GlobalData, MINOR_VERSION, VERSION};
use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::pipe::{PipeReader, PipeWriter};
use crate::table::{FormTable, RefId};
use crate::{
    FLAG_REFR_MOVE, GLOBAL_DATA_GLOBALS, GLOBAL_DATA_LOCATION, GLOBAL_DATA_TEMP_EFFECTS,
    PLAYER_FORM_ID, SAVE_TYPE_ACHR,
};

/// Where the player was when the save was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// An interior cell with a fixed FormID.
    Interior {
        /// Cell FormID.
        cell: FormId,
    },

    /// An exterior cell addressed by worldspace and grid square.
    Exterior {
        /// Worldspace FormID.
        worldspace: FormId,

        /// Exterior cell grid coordinates.
        grid: CellGrid,
    },
}

/// Reference-space state restored from a save.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveState {
    /// Cell or exterior grid containing the player.
    pub place: Place,

    /// Player feet position and reference rotation.
    pub transform: Transform,

    /// Changed global values referenced by FormID.
    pub globals: Vec<(FormId, f32)>,
}

/// Legacy name kept for callers that describe the restored state.
pub type State = SaveState;

/// Inputs for writing one `.fos` save file.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveDocument {
    /// Header shown in the save menu and written to the container.
    pub header: Header,

    /// Plugin load order recorded in the save.
    pub plugins: Vec<String>,

    /// Place and player pose.
    pub state: SaveState,

    /// Optional RGB screenshot; empty writes a black screenshot.
    pub screenshot: Vec<u8>,
}

/// One complete save parsed back into domain state.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSave {
    /// Save header metadata.
    pub header: Header,

    /// Restored state.
    pub state: SaveState,

    /// Plugin names recorded by the save.
    pub plugins: Vec<String>,
}

impl SaveState {
    /// Writes a state to the container structures.
    pub(crate) fn to_file(
        &self,
        header: &Header,
        plugins: &[String],
        screenshot: &[u8],
    ) -> Result<FosFile> {
        let mut table = FormTable::default();

        let player_id = FormId::from_raw(PLAYER_FORM_ID);

        let player_ref = table.ref_id(player_id.raw());

        let mut worldspaces = Vec::new();

        let (location, space_ref) = build_location(self, &mut table, &mut worldspaces)?;

        let mut globals = Vec::with_capacity(self.globals.len());

        let mut global_pipe = PipeWriter::new();
        global_pipe.vsval(self.globals.len() as u32);

        for &(form, value) in &self.globals {
            let reference = table.ref_id(form.raw());
            global_pipe.ref_id(reference).f32(value);
            globals.push((reference, value));
        }

        let globals_before = vec![
            GlobalData {
                kind: GLOBAL_DATA_LOCATION,
                data: location,
            },
            GlobalData {
                kind: GLOBAL_DATA_GLOBALS,
                data: global_pipe.finish(),
            },
        ];

        let form_data = player_data::encode(space_ref, self.transform);

        let change_forms = vec![ChangeForm {
            ref_id: player_ref,
            flags: FLAG_REFR_MOVE,
            save_type: SAVE_TYPE_ACHR,
            version: MINOR_VERSION,
            data: form_data,
        }];

        Ok(FosFile {
            header: header.clone(),
            screenshot: screenshot.to_vec(),
            minor_version: MINOR_VERSION,
            plugins: plugins.to_vec(),
            globals_before,
            change_forms,
            globals_after: vec![GlobalData {
                kind: GLOBAL_DATA_TEMP_EFFECTS,
                data: Vec::new(),
            }],
            form_ids: table.into_ids(),
            worldspaces,
            history: Vec::new(),
        })
    }

    /// Extracts domain state from a parsed container.
    pub(crate) fn from_file(file: &FosFile) -> Result<Self> {
        let location = file
            .globals_before
            .iter()
            .find(|entry| entry.kind == GLOBAL_DATA_LOCATION)
            .ok_or(SaveError::MissingData {
                field: "location block",
            })?;

        let parsed = parse_location(&location.data, &file.form_ids)?;

        let player = player_data::decode(file)?;

        let transform = player.unwrap_or(Transform::new(
            Position::new(parsed.position[0], parsed.position[1], parsed.position[2]),
            Rotation::ZERO,
        ));

        let globals = parse_globals(file)?;

        Ok(Self {
            place: parsed.place,
            transform,
            globals,
        })
    }
}

/// Builds the location pipe block, recording its references in the table.
fn build_location(
    state: &SaveState,
    table: &mut FormTable,
    worldspaces: &mut Vec<u32>,
) -> Result<(Vec<u8>, RefId)> {
    let mut pipe = PipeWriter::new();
    pipe.u32(0);

    let (worldspace_ref, grid_x, grid_y, space_ref) = match state.place {
        Place::Interior { cell } => {
            let cell_ref = table.ref_id(cell.raw());
            (RefId::default(), 0, 0, cell_ref)
        }
        Place::Exterior { worldspace, grid } => {
            let world_ref = table.ref_id(worldspace.raw());
            worldspaces.push(worldspace.raw());
            (world_ref, grid.x, grid.y, world_ref)
        }
    };

    let position = state.transform.position;
    pipe.ref_id(worldspace_ref)
        .i32(grid_x)
        .i32(grid_y)
        .ref_id(space_ref)
        .f32(position.x)
        .f32(position.y)
        .f32(position.z)
        .ref_id(RefId::default())
        .u32(0)
        .u32(0)
        .u32(0)
        .u8(0);

    Ok((pipe.finish(), space_ref))
}

/// Location fields decoded from the global data block.
struct ParsedLocation {
    /// Player place.
    place: Place,

    /// Reference-space player feet position.
    position: [f32; 3],
}

/// Parses the location block and resolves its references.
fn parse_location(data: &[u8], form_ids: &[u32]) -> Result<ParsedLocation> {
    let mut pipe = PipeReader::new(data, 0);

    let _next_created = pipe.u32()?;

    let worldspace_ref = pipe.ref_id()?;

    let grid_x = pipe.i32()?;

    let grid_y = pipe.i32()?;

    let space_ref = pipe.ref_id()?;

    let position = [pipe.f32()?, pipe.f32()?, pipe.f32()?];

    let _loading_menu = (
        pipe.ref_id()?,
        pipe.u32()?,
        pipe.u32()?,
        pipe.u32()?,
        pipe.u8()?,
    );
    pipe.finish("location block")?;

    let space_id = space_ref.form_id(form_ids).ok_or(SaveError::MissingData {
        field: "player location reference",
    })?;

    let place = match worldspace_ref.form_id(form_ids) {
        Some(worldspace) if worldspace != 0 => Place::Exterior {
            worldspace: FormId::from_raw(worldspace),
            grid: CellGrid {
                x: grid_x,
                y: grid_y,
            },
        },
        _ => Place::Interior {
            cell: FormId::from_raw(space_id),
        },
    };

    Ok(ParsedLocation { place, position })
}

/// Parses changed globals and resolves their references.
fn parse_globals(file: &FosFile) -> Result<Vec<(FormId, f32)>> {
    let Some(entry) = file
        .globals_before
        .iter()
        .find(|entry| entry.kind == GLOBAL_DATA_GLOBALS)
    else {
        return Ok(Vec::new());
    };

    let mut pipe = PipeReader::new(&entry.data, 0);

    let count = pipe.vsval()? as usize;

    if count > pipe.remaining() / 2 {
        return Err(SaveError::malformed(0, "global list count does not fit"));
    }

    let mut globals = Vec::with_capacity(count);

    for _ in 0..count {
        let reference = pipe.ref_id()?;

        let value = pipe.f32()?;

        let form = reference
            .form_id(&file.form_ids)
            .ok_or_else(|| SaveError::malformed(0, "unresolved global reference"))?;
        globals.push((FormId::from_raw(form), value));
    }

    pipe.finish("globals block")?;

    Ok(globals)
}

/// Player change-form payload (`PlayerCharacter::SaveGame` and `Character`).
mod player_data {
    use super::*;

    /// Fixed mobile-object fields after the reference data.
    const MOBILE_TAIL: [usize; 12] = [1, 1, 1, 1, 1, 1, 1, 1, 4, 4, 1, 1];

    /// Fixed actor fields written by every actor form.
    const ACTOR_FIXED: [usize; 31] = [
        4, 1, 1, 1, 1, 4, 1, 4, 1, 1, 1, 1, 1, 1, 4, 4, 4, 1, 1, 1, 4, 4, 1, 1, 4, 1, 4, 1, 4, 4, 4,
    ];

    /// Fixed mover fields before the failed path destination.
    const MOVER_FIXED: [usize; 19] = [2, 2, 1, 4, 1, 4, 1, 1, 12, 12, 4, 1, 1, 1, 1, 1, 4, 4, 4];

    /// Fixed pathing-location fields.
    const PATHING_LOCATION: [usize; 4] = [4, 2, 1, 1];

    /// Player-only mover fields after the shared mover data.
    const PLAYER_MOVER: [usize; 4] = [12, 4, 4, 4];

    /// Fixed player fields after `Character::SaveGame`.
    const PLAYER_FIXED: [usize; 55] = [
        1, 1, 1, 1, 4, 4, 4, 4, 1, 1, 4, 4, 1, 4, 1, 1, 1, 1, 4, 12, 4, 4, 4, 1, 4, 4, 4, 1, 4, 4,
        1, 1, 4, 4, 4, 4, 1, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 4, 4,
    ];

    /// Number of actor values in each player modifier list.
    const ACTOR_VALUES: usize = 77;

    /// Encodes the full player change-form pipe buffer.
    pub(super) fn encode(space_ref: RefId, transform: Transform) -> Vec<u8> {
        let mut pipe = PipeWriter::new();
        write_initial_location(&mut pipe, space_ref, transform);

        for _ in 0..(ACTOR_VALUES * 3 + 1) {
            pipe.f32(0.0);
        }

        pipe.u8(0xFF);
        write_mobile_and_actor(&mut pipe);
        write_player_tail(&mut pipe);
        pipe.finish()
    }

    /// Writes the 27-byte reference location block and its separator.
    fn write_initial_location(pipe: &mut PipeWriter, space_ref: RefId, transform: Transform) {
        let mut block = [0u8; 27];

        let raw = space_ref.raw();
        block[0] = (raw >> 16) as u8;
        block[1] = (raw >> 8) as u8;
        block[2] = raw as u8;

        let position = [
            transform.position.x,
            transform.position.y,
            transform.position.z,
        ];

        let rotation = [
            transform.rotation.pitch,
            transform.rotation.roll,
            transform.rotation.yaw,
        ];

        for (index, value) in position.iter().chain(rotation.iter()).enumerate() {
            block[3 + index * 4..7 + index * 4].copy_from_slice(&value.to_le_bytes());
        }

        pipe.bytes(&block);
    }

    /// Writes the mobile-object, actor and mover fields for a stationary
    /// player with no AI process.
    fn write_mobile_and_actor(pipe: &mut PipeWriter) {
        pipe.zeros(&MOBILE_TAIL)
            .ref_id(RefId::default())
            .ref_id(RefId::default());
        pipe.zeros(&ACTOR_FIXED)
            .ref_id(RefId::default())
            .ref_id(RefId::default())
            .ref_id(RefId::default());
        pipe.zeros(&MOVER_FIXED)
            .zeros(&[12])
            .ref_id(RefId::default())
            .ref_id(RefId::default())
            .ref_id(RefId::default())
            .zeros(&PATHING_LOCATION)
            .ref_id(RefId::default())
            .u8(0)
            .zeros(&PLAYER_MOVER)
            .zeros(&[1, 1]);
    }

    /// Writes the player-only tail fields and empty dynamic lists.
    fn write_player_tail(pipe: &mut PipeWriter) {
        pipe.zeros(&PLAYER_FIXED);
        pipe.zeros(&[4, 4, 4, 4, 4]);
        pipe.zeros(&[1, 4]);

        for _ in 0..11 {
            pipe.ref_id(RefId::default());
        }

        for _ in 0..5 {
            pipe.vsval(0);
        }

        for _ in 0..4 {
            pipe.vsval(0);
        }

        pipe.zeros(&[4, 4, 4, 4, 4]);
        pipe.vsval(0).vsval(0).vsval(0);
        pipe.zeros(&[4, 4, 4]);
        pipe.vsval(0);
        pipe.zeros(&[1, 1, 1]);

        for _ in 0..8 {
            pipe.u32(0);
        }

        for _ in 0..4 {
            pipe.vsval(0);
        }
    }

    /// Reads the reference location from the player's change form.
    pub(super) fn decode(file: &FosFile) -> Result<Option<Transform>> {
        let Some(form) = file.change_forms.iter().find(|form| {
            form.save_type == SAVE_TYPE_ACHR
                && form.ref_id.form_id(&file.form_ids) == Some(PLAYER_FORM_ID)
        }) else {
            return Ok(None);
        };

        let size = if form.flags & 0x8 != 0 {
            34
        } else if form.flags & 0x6 != 0 {
            27
        } else {
            return Ok(None);
        };

        let mut pipe = PipeReader::new(&form.data, 0);

        let block = pipe.bytes(size)?;

        let position = [
            f32::from_le_bytes([block[3], block[4], block[5], block[6]]),
            f32::from_le_bytes([block[7], block[8], block[9], block[10]]),
            f32::from_le_bytes([block[11], block[12], block[13], block[14]]),
        ];

        let rotation = [
            f32::from_le_bytes([block[15], block[16], block[17], block[18]]),
            f32::from_le_bytes([block[19], block[20], block[21], block[22]]),
            f32::from_le_bytes([block[23], block[24], block[25], block[26]]),
        ];

        Ok(Some(Transform::new(
            Position::new(position[0], position[1], position[2]),
            Rotation {
                pitch: rotation[0],
                roll: rotation[1],
                yaw: rotation[2],
            },
        )))
    }
}

impl SaveDocument {
    /// Builds the parsed container representation.
    pub fn to_file(&self) -> Result<FosFile> {
        if self.header.version != VERSION {
            return Err(SaveError::UnsupportedVersion {
                version: self.header.version,
            });
        }

        self.state
            .to_file(&self.header, &self.plugins, &self.screenshot)
    }
}
