//! ObScript records: header, bytecode, source text, locals and references.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{text, text_lossy, u32_value};
use crate::error::{DataError, Result};
use crate::signature::{EDID, SCDA, SCHR, SCRO, SCRV, SCTX, SCVR, SLSD};

/// The `SCHR` header length stored in every compiled script.
const HEADER_BYTES: usize = 20;

/// The `SLSD` local variable payload length.
const LOCAL_BYTES: usize = 24;

/// Offset of the compiled data size word in `SCHR`.
const HEADER_DATA_SIZE: usize = 8;

/// Offset of the last assigned local variable ID in `SCHR`.
const HEADER_LAST_VARIABLE: usize = 12;

/// Flag byte selecting a quest script.
const HEADER_QUEST_FLAG: usize = 16;

/// Flag byte selecting a magic-effect script.
const HEADER_EFFECT_FLAG: usize = 17;

/// Flag byte selecting compiled script data.
const HEADER_COMPILED_FLAG: usize = 18;

/// The local variable value starts at this byte in `SLSD`.
const LOCAL_VALUE_OFFSET: usize = 8;

/// The local variable string flag sits at this byte in `SLSD`.
const LOCAL_STRING_OFFSET: usize = 16;

/// One compiled script record (`SCPT`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Script {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Header fields from `SCHR`.
    pub header: ScriptHeader,

    /// Source text from `SCTX`, kept for diagnostics.
    pub source: Option<String>,

    /// Compiled line data from `SCDA`.
    pub bytecode: Vec<u8>,

    /// Local variable templates from `SLSD` and `SCVR`.
    pub variables: Vec<ScriptVariable>,

    /// Referenced forms and local reference variables from `SCRO` and `SCRV`.
    pub references: Vec<ScriptReference>,
}

/// Header fields stored in the `SCHR` subrecord.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptHeader {
    /// Variable count word stored in `SCHR`.
    ///
    /// It records how many local variable templates the compiler emitted; the
    /// decoder reads it before the `SLSD` entries.
    pub variable_count: u32,

    /// Number of referenced-object entries the record should contain.
    pub reference_count: u32,

    /// Compiled bytecode size in bytes.
    pub data_size: u32,

    /// Highest local variable ID assigned by the compiler.
    pub last_variable_id: u32,

    /// Whether this is a quest script.
    pub is_quest: bool,

    /// Whether this is a magic-effect script.
    pub is_magic_effect: bool,

    /// Whether the record carries compiled data.
    pub is_compiled: bool,
}

/// One local variable template from `SLSD` and its `SCVR` name.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptVariable {
    /// Variable ID used by bytecode operands and save entries.
    pub id: u32,

    /// Initial value stored in `SLSD`.
    pub initial_value: f64,

    /// Whether the variable carries the saved string flag.
    pub is_string: bool,

    /// Source name from the following `SCVR`, when present.
    pub name: Option<String>,
}

/// One entry in the script's referenced-object table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptReference {
    /// Direct form reference from `SCRO`.
    Form {
        /// File-local form ID, resolved by the loader.
        form: FormId,
    },

    /// Reference loaded from a local variable identified by `SCRV`.
    Variable {
        /// Local variable ID whose value supplies a form ID at runtime.
        variable_id: u32,
    },
}

impl Script {
    /// Decodes an `SCPT` subrecord stream.
    ///
    /// The record's `SCHR`, `SCDA`, `SCTX`, `SLSD`/`SCVR` and `SCRO`/`SCRV`
    /// subrecords are decoded in file order. Only the first script block is
    /// kept; embedded result scripts in other record types use the same
    /// subrecord grammar and are split separately.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut script = Self::default();
        let mut header = None;
        let mut current_variable = None;

        for (signature, data) in fields {
            match signature {
                EDID => script.editor_id = Some(text(signature, data)?),
                SCTX => script.source = Some(text_lossy(data)),
                SCHR => header = Some(decode_header(data)?),
                SCDA => script.bytecode = data.to_vec(),
                SLSD => {
                    let variable = decode_variable(data)?;
                    script.variables.push(variable);
                    current_variable = Some(script.variables.len() - 1);
                }
                SCVR => {
                    if let Some(index) = current_variable
                        && let Some(variable) = script.variables.get_mut(index)
                    {
                        variable.name = Some(text(signature, data)?);
                    }
                }
                SCRO => {
                    let form = FormId::from_raw(u32_value(signature, data)?);
                    script.references.push(ScriptReference::Form { form });
                }
                SCRV => {
                    let variable_id = u32_value(signature, data)?;
                    script
                        .references
                        .push(ScriptReference::Variable { variable_id });
                }
                _ => {}
            }
        }

        script.header = header.ok_or(DataError::MissingScriptHeader)?;

        Ok(script)
    }
}

/// Decodes the fixed `SCHR` header payload.
fn decode_header(data: &[u8]) -> Result<ScriptHeader> {
    let signature = SCHR;

    if data.len() < HEADER_BYTES {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: HEADER_BYTES,
        });
    }

    let word = |offset: usize| -> u32 {
        u32::from_le_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ])
    };
    let data_size = word(HEADER_DATA_SIZE);

    Ok(ScriptHeader {
        variable_count: word(0),
        reference_count: word(4),
        data_size,
        last_variable_id: word(HEADER_LAST_VARIABLE),
        is_quest: data[HEADER_QUEST_FLAG] != 0,
        is_magic_effect: data[HEADER_EFFECT_FLAG] != 0,
        is_compiled: data[HEADER_COMPILED_FLAG] != 0,
    })
}

/// Decodes one fixed `SLSD` local variable payload.
fn decode_variable(data: &[u8]) -> Result<ScriptVariable> {
    if data.len() < LOCAL_BYTES {
        return Err(DataError::WrongSize {
            signature: SLSD,
            size: data.len(),
            expected: LOCAL_BYTES,
        });
    }

    let id = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let value_bytes: [u8; 8] = data[LOCAL_VALUE_OFFSET..LOCAL_VALUE_OFFSET + 8]
        .try_into()
        .map_err(|_| DataError::WrongSize {
            signature: SLSD,
            size: data.len(),
            expected: LOCAL_BYTES,
        })?;

    Ok(ScriptVariable {
        id,
        initial_value: f64::from_le_bytes(value_bytes),
        is_string: data[LOCAL_STRING_OFFSET] != 0,
        name: None,
    })
}
