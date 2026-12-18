//! Class records (`CLAS`): tag skills, service flags and SPECIAL attributes.

use openfnv_formats_esm::Signature;

use crate::bytes::{i32_value, text, u32_value};
use crate::error::{DataError, Result};
use crate::records::actor_base::ActorAttributes;
use crate::records::actor_value::ActorValue;
use crate::signature::{ATTR, DATA, EDID, FULL};

/// Number of tag-skill words in `DATA`.
const TAG_SKILL_COUNT: usize = 4;

/// Minimum `DATA` payload carrying the four tag skills.
const TAG_SKILL_BYTES: usize = TAG_SKILL_COUNT * 4;

/// Number of bytes in `ATTR`.
const ATTRIBUTE_BYTES: usize = 7;

/// A decoded `CLAS` record used by class checks and player tag skills.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Class {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Tagged skills stored as actor values.
    pub tag_skills: Vec<ActorValue>,

    /// Raw class flags word from `DATA`.
    pub flags: u32,

    /// Service flags word from `DATA`.
    pub services: u32,

    /// Trained skill byte from `DATA`, or `-1` when unset.
    pub teaches: i8,

    /// Highest trainer skill level advertised by the class record.
    pub max_training: u8,

    /// Default SPECIAL attributes from `ATTR`.
    pub attributes: ActorAttributes,
}

impl Class {
    /// Decodes a `CLAS` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut class = Self {
            teaches: -1,
            ..Self::default()
        };

        for (signature, data) in fields {
            class.apply(signature, data)?;
        }

        Ok(class)
    }

    /// Applies one class subrecord.
    fn apply(&mut self, tag: Signature, record: &[u8]) -> Result<()> {
        match tag {
            EDID => self.editor_id = Some(text(tag, record)?),
            FULL => self.name = Some(text(tag, record)?),
            DATA => self.apply_data(record)?,
            ATTR => self.apply_attributes(record)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes tag skills, flags, services and training from `DATA`.
    fn apply_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < TAG_SKILL_BYTES {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: TAG_SKILL_BYTES,
            });
        }

        self.tag_skills.clear();

        for index in 0..TAG_SKILL_COUNT {
            let start = index * 4;
            let raw = i32_value(DATA, &data[start..start + 4])?;

            if let Some(value) = ActorValue::from_index(raw)
                && value.is_skill()
            {
                self.tag_skills.push(value);
            }
        }

        if data.len() >= 24 {
            self.flags = u32_value(DATA, &data[16..20])?;
            self.services = u32_value(DATA, &data[20..24])?;
        }

        if data.len() >= 26 {
            self.teaches = data[24] as i8;
            self.max_training = data[25];
        }

        Ok(())
    }

    /// Decodes the seven default SPECIAL attribute bytes from `ATTR`.
    fn apply_attributes(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < ATTRIBUTE_BYTES {
            return Err(DataError::WrongSize {
                signature: ATTR,
                size: data.len(),
                expected: ATTRIBUTE_BYTES,
            });
        }

        self.attributes = ActorAttributes::from_bytes(&data[..ATTRIBUTE_BYTES]);

        Ok(())
    }

    /// Returns whether the guard class flag is set.
    #[must_use]
    pub const fn is_guard(&self) -> bool {
        self.flags & 0x02 != 0
    }

    /// Returns whether a skill is one of this class's tag skills.
    #[must_use]
    pub fn is_tag_skill(&self, skill: ActorValue) -> bool {
        self.tag_skills.contains(&skill)
    }
}
