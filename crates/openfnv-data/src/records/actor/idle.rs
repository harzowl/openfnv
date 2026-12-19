//! Actor idle animation records (`IDLE`): model path and playback metadata.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value as read_u32};
use crate::error::{DataError, Result};
use crate::signature::{ANAM, DATA, EDID, FULL, MODL};

/// Minimum bytes in an idle record `DATA` payload.
const IDLE_DATA_MIN_BYTES: usize = 6;

/// Bytes in an idle record `ANAM` payload.
const IDLE_PARENT_BYTES: usize = 8;

/// One decoded `IDLE` record and its playback metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Idle {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`, when present.
    pub name: Option<String>,

    /// Animation file path from `MODL`.
    pub model: Option<String>,

    /// Optional parent idle form from the first `ANAM` word.
    pub parent: Option<FormId>,

    /// Optional sibling idle form from the second `ANAM` word.
    pub previous_sibling: Option<FormId>,

    /// Animation group section byte from `DATA`.
    pub section: u8,

    /// Minimum loop count from `DATA`.
    pub looping_min: u8,

    /// Maximum loop count from `DATA`.
    pub looping_max: u8,

    /// Replay delay in animation ticks from `DATA`.
    pub replay_delay: i16,

    /// Idle flags byte from `DATA`.
    pub flags: u8,
}

impl Idle {
    /// Decodes an `IDLE` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut idle = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => idle.editor_id = Some(text(signature, data)?),
                FULL => idle.name = Some(text(signature, data)?),
                MODL => idle.model = Some(text(signature, data)?),
                ANAM => apply_links(&mut idle, signature, data)?,
                DATA => apply_data(&mut idle, signature, data)?,
                _ => {}
            }
        }

        Ok(idle)
    }
}

/// Reads the optional parent and previous-sibling idle forms from `ANAM`.
fn apply_links(idle: &mut Idle, signature: Signature, data: &[u8]) -> Result<()> {
    if data.len() < IDLE_PARENT_BYTES {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: IDLE_PARENT_BYTES,
        });
    }

    let parent = read_u32(signature, &data[..4])?;
    let sibling = read_u32(signature, &data[4..8])?;

    idle.parent = (parent != 0).then(|| FormId::from_raw(parent));
    idle.previous_sibling = (sibling != 0).then(|| FormId::from_raw(sibling));

    Ok(())
}

/// Decodes the eight-byte idle playback `DATA` payload.
fn apply_data(idle: &mut Idle, signature: Signature, data: &[u8]) -> Result<()> {
    if data.len() < IDLE_DATA_MIN_BYTES {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: IDLE_DATA_MIN_BYTES,
        });
    }

    idle.section = data[0];
    idle.looping_min = data[1];
    idle.looping_max = data[2];
    idle.replay_delay = i16::from_le_bytes([data[4], data[5]]);
    idle.flags = data.get(6).copied().unwrap_or(0);

    Ok(())
}
