//! Class records (`CLAS`): tag skills, service flags and SPECIAL attributes.

use std::ops::{Deref, DerefMut};

use openfnv_formats_esm::Signature;

use crate::bytes::{i32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::records::actor_base::ActorAttributes;
use crate::records::actor_value::ActorValue;
use crate::signature::{ATTR, DATA, EDID, FULL};

/// Number of tag-skill words in `DATA`.
const TAG_SKILL_COUNT: usize = 4;

/// Minimum `DATA` data carrying the four tag skills.
const TAG_SKILL_BYTES: usize = TAG_SKILL_COUNT * 4;

/// Number of bytes in `ATTR`.
const ATTRIBUTE_BYTES: usize = 7;

/// `DATA` flags, services and training limits carried by a class record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClassData {
    /// Raw class flags word from `DATA`.
    pub flags: u32,

    /// Service flags word from `DATA`.
    pub services: u32,

    /// Trained skill byte from `DATA`, or `-1` when unset.
    pub teaches: i8,

    /// Highest trainer skill level advertised by the class record.
    pub max_training: u8,
}

impl ClassData {
    /// Returns whether the guard class flag is set.
    #[must_use]
    pub const fn is_guard(&self) -> bool {
        self.flags & 0x02 != 0
    }
}

/// A decoded `CLAS` record used by class checks and player tag skills.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Class {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Tagged skills stored as actor values.
    pub tag_skills: Vec<ActorValue>,

    /// Flags, services and training limits from `DATA`.
    pub data: ClassData,

    /// Default SPECIAL attributes from `ATTR`.
    pub attributes: ActorAttributes,
}

impl Deref for Class {
    type Target = ClassData;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for Class {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl Class {
    /// Decodes a `CLAS` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut class = Self::default();

        class.data.teaches = -1;

        for crate::RecordField { signature, data } in fields {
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
            return Err(DataError::wrong_size(DATA, data.len(), TAG_SKILL_BYTES));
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
            self.data.flags = uni32_value(DATA, &data[16..20])?;
            self.data.services = uni32_value(DATA, &data[20..24])?;
        }

        if data.len() >= 26 {
            self.data.teaches = data[24] as i8;
            self.data.max_training = data[25];
        }

        Ok(())
    }

    /// Decodes the seven default SPECIAL attribute bytes from `ATTR`.
    fn apply_attributes(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < ATTRIBUTE_BYTES {
            return Err(DataError::wrong_size(ATTR, data.len(), ATTRIBUTE_BYTES));
        }

        self.attributes = ActorAttributes::from_bytes(&data[..ATTRIBUTE_BYTES]);

        Ok(())
    }

    /// Returns whether the guard class flag is set.
    #[must_use]
    pub const fn is_guard(&self) -> bool {
        self.data.flags & 0x02 != 0
    }

    /// Returns whether a skill is one of this class's tag skills.
    #[must_use]
    pub fn is_tag_skill(&self, skill: ActorValue) -> bool {
        self.tag_skills.contains(&skill)
    }
}
