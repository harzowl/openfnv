//! Race records (`RACE`): playable and child flags plus default voices.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::{
    bytes::{text, u32_value},
    error::{DataError, Result},
    records::actor::appearance::FaceGenValues,
    signature::{
        DATA, EDID, ENAM, FGGA, FGGS, FGTS, FNAM, FULL, HNAM, ICON, INDX, MNAM, MODL, NAM0, NAM1,
        VTCK,
    },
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
#[derive(Debug, Clone, Default, PartialEq)]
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

    /// Male head model slots from the race head-data block.
    pub male_head_parts: Vec<RacePart>,

    /// Female head model slots from the race head-data block.
    pub female_head_parts: Vec<RacePart>,

    /// Male body model slots from the race body-data block.
    pub male_body_parts: Vec<RacePart>,

    /// Female body model slots from the race body-data block.
    pub female_body_parts: Vec<RacePart>,

    /// Selectable hair style forms from the race `HNAM` list.
    pub hair_styles: Vec<FormId>,

    /// Selectable eye colour forms from the race `ENAM` list.
    pub eye_colors: Vec<FormId>,

    /// Male FaceGen shape and texture coordinates.
    pub male_facegen: FaceGenValues,

    /// Female FaceGen shape and texture coordinates.
    pub female_facegen: FaceGenValues,
}

/// One indexed race head or body model slot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RacePart {
    /// Part slot from `INDX`.
    pub index: u32,

    /// Model path from `MODL`, when the slot carries a model.
    pub model: Option<String>,

    /// Skin texture path from `ICON`, when present.
    pub texture: Option<String>,
}

/// Which race model list the decoder is currently filling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartPhase {
    /// Before the head or body marker.
    None,

    /// Male or female head slots.
    Head,

    /// Male or female body slots.
    Body,

    /// FaceGen arrays after the model lists.
    FaceGen,
}

/// Which race model list receives indexed parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartSide {
    /// No active side.
    None,

    /// Male slot list.
    Male,

    /// Female slot list.
    Female,
}

impl Race {
    /// Decodes a `RACE` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut race = Self::default();
        let mut phase = PartPhase::None;
        let mut side = PartSide::None;
        let mut facegen_side = PartSide::None;

        for (signature, data) in fields {
            race.apply(signature, data)?;

            if signature == NAM0 {
                phase = PartPhase::Head;
                side = PartSide::None;
            } else if signature == NAM1 {
                phase = PartPhase::Body;
                side = PartSide::None;
            } else if signature == HNAM || signature == ENAM {
                phase = PartPhase::FaceGen;
                side = PartSide::None;
                facegen_side = PartSide::None;
                race.apply_facegen_list(signature, data)?;
            } else if phase == PartPhase::FaceGen {
                if signature == MNAM {
                    facegen_side = PartSide::Male;
                } else if signature == FNAM {
                    facegen_side = PartSide::Female;
                } else if matches!(signature, FGGS | FGGA | FGTS) {
                    race.apply_facegen_field(facegen_side, signature, data)?;
                }
            } else if signature == MNAM {
                side = PartSide::Male;
            } else if signature == FNAM {
                side = PartSide::Female;
            } else if phase == PartPhase::Head || phase == PartPhase::Body {
                race.apply_part_field(phase, side, signature, data)?;
            }
        }

        Ok(race)
    }

    /// Applies one FaceGen coordinate array to the selected sex side.
    fn apply_facegen_field(
        &mut self,
        side: PartSide,
        signature: Signature,
        chunk: &[u8],
    ) -> Result<()> {
        let target = match side {
            PartSide::Male => &mut self.male_facegen,
            PartSide::Female => &mut self.female_facegen,
            PartSide::None => return Ok(()),
        };
        target.apply_field(signature, chunk)?;

        Ok(())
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

    /// Applies an `INDX` or `MODL` subrecord while decoding a model list.
    fn apply_part_field(
        &mut self,
        phase: PartPhase,
        side: PartSide,
        tag: Signature,
        chunk: &[u8],
    ) -> Result<()> {
        if side == PartSide::None {
            return Ok(());
        }

        let parts = match (phase, side) {
            (PartPhase::Head, PartSide::Male) => &mut self.male_head_parts,
            (PartPhase::Head, PartSide::Female) => &mut self.female_head_parts,
            (PartPhase::Body, PartSide::Male) => &mut self.male_body_parts,
            (PartPhase::Body, PartSide::Female) => &mut self.female_body_parts,
            _ => return Ok(()),
        };

        match tag {
            INDX => parts.push(RacePart {
                index: u32_value(INDX, chunk)?,
                model: None,
                texture: None,
            }),
            MODL => {
                if let Some(part) = parts.last_mut() {
                    part.model = Some(text(MODL, chunk)?);
                }
            }
            ICON => {
                if let Some(part) = parts.last_mut() {
                    part.texture = Some(text(ICON, chunk)?);
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// Appends a `HNAM` hair list or `ENAM` eye-colour list.
    fn apply_facegen_list(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        let links = crate::bytes::form_links(signature, data)?;
        let target = if signature == HNAM {
            &mut self.hair_styles
        } else {
            &mut self.eye_colors
        };

        target.extend(links.into_iter().filter(|form| form.raw() != 0));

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
