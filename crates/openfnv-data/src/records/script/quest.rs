//! Quest records (`QUST`): flags, processing delay and attached script.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, flag, text, u32_value};
use crate::error::Result;
use crate::signature::{DATA, EDID, FULL, SCRI};

/// `DATA` flag marking a quest enabled at new-game start.
const START_GAME_ENABLED: u8 = 0x01;

/// Fields decoded from a `QUST` record needed by the script scheduler.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Quest {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Quest script form from `SCRI`.
    pub script: Option<FormId>,

    /// Raw `DATA` flags byte from `QUST`.
    ///
    /// Bit 0 marks the quest enabled at new-game start; other bits are kept so
    /// the original byte can be preserved.
    pub flags: u8,

    /// Raw `DATA` priority byte from `QUST`.
    ///
    /// The scheduler keeps the value with the quest record but does not use it
    /// to order script execution.
    pub priority: u8,

    /// Script processing delay in seconds from `DATA`; zero means the default.
    pub script_delay: f32,
}

impl Quest {
    /// Decodes a `QUST` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut quest = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => quest.editor_id = Some(text(signature, data)?),
                FULL => quest.name = Some(text(signature, data)?),
                SCRI => quest.script = Some(FormId::from_raw(u32_value(signature, data)?)),
                DATA => decode_data(&mut quest, data)?,
                _ => {}
            }
        }

        Ok(quest)
    }

    /// Returns whether the quest starts enabled in a new game.
    #[must_use]
    pub const fn is_start_game_enabled(&self) -> bool {
        self.flags & START_GAME_ENABLED != 0
    }
}

/// Applies the `DATA` flags, priority and script-delay fields.
fn decode_data(quest: &mut Quest, data: &[u8]) -> Result<()> {
    quest.flags = flag(data);

    if let Some(priority) = data.get(1) {
        quest.priority = *priority;
    }

    if data.len() >= 8 {
        quest.script_delay = f32_value(DATA, data.get(4..8).unwrap_or_default())?;
    }

    Ok(())
}
