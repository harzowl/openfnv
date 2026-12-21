//! Quest records (`QUST`): flags, stages, objectives and script links.

use super::record::Script;
use crate::bytes::{f32_value, flag, text, uni32_value};
use crate::error::Result;
use crate::field::OwnedRecordField;
use crate::signature::{
    DATA, EDID, FULL, INDX, NNAM, QOBJ, QSDT, QSTA, SCDA, SCHR, SCRI, SCRO, SCRV, SCTX, SCVR, SLSD,
};
use openfnv_core::FormId;

/// `DATA` flag marking a quest enabled at new-game start.
const START_GAME_ENABLED: u8 = 0x01;

/// Fields decoded from a `QUST` record needed by the opening and scheduler.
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

    /// Quest stages in record order.
    pub stages: Vec<QuestStage>,

    /// Quest objectives in record order.
    pub objectives: Vec<QuestObjective>,
}

/// One quest stage entry and its embedded stage script.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestStage {
    /// Stage index from `INDX`.
    pub index: u16,

    /// Stage flags from `QSDT`; bit zero marks a completion stage.
    pub flags: u8,

    /// Embedded stage script from the stage's `SCHR`/`SCDA` subrecords.
    pub script: Option<Script>,
}

/// One quest objective entry with display text and target reference.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestObjective {
    /// Objective index from `QOBJ`.
    pub index: u16,

    /// Objective display text from `NNAM`.
    pub text: Option<String>,

    /// Target reference from `QSTA`, when present.
    pub target: Option<FormId>,

    /// Objective target flags word from `QSTA`.
    pub target_flags: u32,
}

impl Quest {
    /// Decodes a `QUST` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut quest = Self::default();
        let mut current_stage: Option<StageBuilder> = None;
        let mut current_objective: Option<QuestObjective> = None;

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => quest.editor_id = Some(text(signature, data)?),
                FULL => quest.name = Some(text(signature, data)?),
                SCRI => quest.script = Some(FormId::from_raw(uni32_value(signature, data)?)),
                DATA => decode_data(&mut quest, data)?,
                INDX => {
                    flush_stage(&mut quest, &mut current_stage)?;

                    let index = stage_index(data);
                    current_stage = Some(StageBuilder {
                        index,
                        ..StageBuilder::default()
                    });
                }
                QSDT => {
                    if let Some(stage) = current_stage.as_mut() {
                        stage.flags = flag(data);
                    }
                }
                QOBJ => {
                    flush_stage(&mut quest, &mut current_stage)?;
                    flush_objective(&mut quest, &mut current_objective);
                    current_objective = Some(QuestObjective {
                        index: stage_index(data),
                        ..QuestObjective::default()
                    });
                }
                NNAM => {
                    if let Some(objective) = current_objective.as_mut() {
                        objective.text = Some(text(signature, data)?);
                    }
                }
                QSTA => {
                    if let Some(objective) = current_objective.as_mut() {
                        decode_target(objective, data)?;
                    }
                }
                SCHR | SCDA | SCTX | SLSD | SCVR | SCRO | SCRV => {
                    if let Some(stage) = current_stage.as_mut() {
                        stage
                            .script_fields
                            .push(OwnedRecordField::new(crate::RecordField::new(
                                signature, data,
                            )));
                    }
                }
                _ => {}
            }
        }

        flush_stage(&mut quest, &mut current_stage)?;
        flush_objective(&mut quest, &mut current_objective);

        Ok(quest)
    }

    /// Returns whether the quest starts enabled in a new game.
    #[must_use]
    pub const fn is_start_game_enabled(&self) -> bool {
        self.flags & START_GAME_ENABLED != 0
    }

    /// Looks up a stage entry by its index field, or returns `None`.
    #[must_use]
    pub fn stage(&self, index: u16) -> Option<&QuestStage> {
        self.stages.iter().find(|stage| stage.index == index)
    }

    /// Looks up an objective entry by its index field, or returns `None`.
    #[must_use]
    pub fn objective(&self, index: u16) -> Option<&QuestObjective> {
        self.objectives
            .iter()
            .find(|objective| objective.index == index)
    }
}

/// Mutable builder collecting subrecords for one stage's embedded script.
#[derive(Default)]
struct StageBuilder {
    /// Stage index.
    index: u16,

    /// Stage flags byte.
    flags: u8,

    /// Script subrecords collected in file order for one stage.
    script_fields: Vec<OwnedRecordField>,
}

/// Finishes one collected stage and decodes its embedded script when present.
fn flush_stage(quest: &mut Quest, current: &mut Option<StageBuilder>) -> Result<()> {
    let Some(stage) = current.take() else {
        return Ok(());
    };
    let script = if stage
        .script_fields
        .iter()
        .any(|field| field.signature == SCDA)
    {
        Some(Script::decode(
            stage.script_fields.iter().map(OwnedRecordField::as_field),
        )?)
    } else {
        None
    };

    quest.stages.push(QuestStage {
        index: stage.index,
        flags: stage.flags,
        script,
    });

    Ok(())
}

/// Finishes one collected objective entry.
fn flush_objective(quest: &mut Quest, current: &mut Option<QuestObjective>) {
    if let Some(objective) = current.take() {
        quest.objectives.push(objective);
    }
}

/// Reads a stage or objective index from a two- or four-byte data.
fn stage_index(data: &[u8]) -> u16 {
    let low = data.first().copied().unwrap_or(0);
    let high = data.get(1).copied().unwrap_or(0);

    u16::from_le_bytes([low, high])
}

/// Reads the target reference and flags pair from an eight-byte `QSTA`.
fn decode_target(objective: &mut QuestObjective, data: &[u8]) -> Result<()> {
    if data.len() < 4 {
        return Ok(());
    }

    let form = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);

    objective.target = (form != 0).then(|| FormId::from_raw(form));

    if data.len() >= 8 {
        objective.target_flags = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    }

    Ok(())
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
