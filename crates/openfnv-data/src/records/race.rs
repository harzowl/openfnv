//! Race records (`RACE`): playable and child flags plus default voices.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::{
    bytes::{text, u32_value},
    error::{DataError, Result},
    signature::{DATA, EDID, FULL, VTCK},
};

/// Offset of the race flags word within `DATA`.
const FLAGS_OFFSET: usize = 32;

/// Minimum `DATA` length carrying the race flags.
const DATA_WITH_FLAGS: usize = FLAGS_OFFSET + 4;

/// Size of the two-voice `VTCK` payload.
const VOICE_BYTES: usize = 8;

/// Race `DATA` bit marking a playable race.
const FLAG_PLAYABLE: u32 = 0x0000_0001;

/// Race `DATA` bit marking a child race.
const FLAG_CHILD: u32 = 0x0000_0004;

/// A decoded `RACE` record used by actor classification and race queries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Race {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Combined playable and child-race bit mask decoded from `DATA`.
    pub flags: u32,

    /// Male default voice from the first `VTCK` word.
    pub male_voice: Option<FormId>,

    /// Female default voice from the second `VTCK` word.
    pub female_voice: Option<FormId>,
}

impl Race {
    /// Decodes a `RACE` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut race = Self::default();

        for (signature, data) in fields {
            race.apply(signature, data)?;
        }

        Ok(race)
    }

    /// Applies one race subrecord.
    fn apply(&mut self, tag: Signature, chunk: &[u8]) -> Result<()> {
        match tag {
            EDID => self.editor_id = Some(text(tag, chunk)?),
            FULL => self.name = Some(text(tag, chunk)?),
            DATA if chunk.len() >= DATA_WITH_FLAGS => {
                self.flags = u32_value(DATA, &chunk[FLAGS_OFFSET..DATA_WITH_FLAGS])?;
            }
            VTCK => self.apply_voices(chunk)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes the male and female default voice links from `VTCK`.
    fn apply_voices(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < VOICE_BYTES {
            return Err(DataError::WrongSize {
                signature: VTCK,
                size: data.len(),
                expected: VOICE_BYTES,
            });
        }

        let male = u32_value(VTCK, &data[..4])?;
        let female = u32_value(VTCK, &data[4..8])?;
        self.male_voice = (male != 0).then(|| FormId::from_raw(male));
        self.female_voice = (female != 0).then(|| FormId::from_raw(female));

        Ok(())
    }

    /// Returns whether the playable flag is set.
    #[must_use]
    pub const fn is_playable(&self) -> bool {
        self.flags & FLAG_PLAYABLE != 0
    }

    /// Returns whether the child race flag is set.
    #[must_use]
    pub const fn is_child(&self) -> bool {
        self.flags & FLAG_CHILD != 0
    }
}
