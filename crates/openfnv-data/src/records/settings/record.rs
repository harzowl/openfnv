//! Game-setting records from `FalloutNV.esm`.

use std::ops::{Deref, DerefMut};

use crate::bytes::{f32_value, flag, text};
use crate::error::Result;
use crate::signature::{DATA, EDID, FLTV, FNAM};

/// Value type selected by the first character of a game-setting editor ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameSettingKind {
    /// Boolean setting (`b`).
    Bool,

    /// Character setting (`c`).
    Char,

    /// Floating-point setting (`f`).
    Float,

    /// Short integer setting (`h`).
    Short,

    /// Signed integer setting (`i`).
    Int,

    /// Unsigned integer setting (`u`).
    Unsigned,

    /// String setting (`s` or `S`).
    String,

    /// Type prefix without a supported scalar representation.
    Other,
}

impl GameSettingKind {
    /// Classifies one editor ID by its retail type-prefix character.
    #[must_use]
    pub fn of(editor_id: &str) -> Self {
        match editor_id.as_bytes().first().copied() {
            Some(b'b') => Self::Bool,
            Some(b'c') => Self::Char,
            Some(b'f') => Self::Float,
            Some(b'h') => Self::Short,
            Some(b'i') => Self::Int,
            Some(b'u') => Self::Unsigned,
            Some(b's' | b'S') => Self::String,
            _ => Self::Other,
        }
    }
}

/// Typed value stored in one game setting.
#[derive(Debug, Clone, PartialEq)]
pub enum GameSettingValue {
    /// Boolean setting decoded from a one- or four-byte data.
    Bool {
        /// Current boolean state.
        value: bool,
    },

    /// Signed integer setting decoded from a four-byte data.
    Int {
        /// Current signed value.
        value: i32,
    },

    /// Unsigned integer setting decoded from a four-byte data.
    Unsigned {
        /// Current unsigned value.
        value: u32,
    },

    /// Floating-point setting decoded from a four-byte data.
    Float {
        /// Current float value.
        value: f32,
    },

    /// UTF-8 setting text decoded up to the first NUL terminator.
    String {
        /// UTF-8 characters from `DATA` restored up to the first NUL terminator.
        value: String,
    },
}

impl GameSettingValue {
    /// Returns the numeric script result for types that `GetGameSetting` returns.
    #[must_use]
    pub fn script_number(&self) -> Option<f64> {
        match self {
            Self::Int { value } => Some(f64::from(*value)),
            Self::Float { value } => Some(f64::from(*value)),
            Self::Bool { .. } | Self::Unsigned { .. } | Self::String { .. } => None,
        }
    }

    /// Formats the value for console `GameSetting` echo lines.
    #[must_use]
    pub fn display_text(&self) -> String {
        match self {
            Self::Bool { value } => u8::from(*value).to_string(),
            Self::Int { value } => value.to_string(),
            Self::Unsigned { value } => value.to_string(),
            Self::Float { value } => format!("{value:.2}"),
            Self::String { value } => value.clone(),
        }
    }
}

/// Fields decoded from a `GMST` record.
///
/// The data is kept as stored bytes because the editor-ID prefix selects
/// whether the setting is a float, integer or string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameSetting {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Encoded bytes from `DATA`, kept verbatim until the editor-ID prefix selects a type.
    pub data: Vec<u8>,
}

impl GameSetting {
    /// Decodes a `GMST` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut setting = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => setting.editor_id = Some(text(signature, data)?),
                DATA => setting.data = data.to_vec(),
                _ => {}
            }
        }

        Ok(setting)
    }

    /// Returns the setting type selected by its editor-ID prefix.
    #[must_use]
    pub fn kind(&self) -> Option<GameSettingKind> {
        self.editor_id.as_deref().map(GameSettingKind::of)
    }

    /// Returns the stored value when the data is a four-byte float.
    #[must_use]
    pub fn float(&self) -> Option<f32> {
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;

        Some(f32::from_le_bytes(bytes))
    }

    /// Returns the stored value when the data is a four-byte integer.
    #[must_use]
    pub fn int(&self) -> Option<i32> {
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;

        Some(i32::from_le_bytes(bytes))
    }

    /// Returns the `DATA` bytes as UTF-8 text only when the editor-ID prefix
    /// marks a string setting.
    #[must_use]
    pub fn string(&self) -> Option<String> {
        (self.kind()? == GameSettingKind::String)
            .then(|| crate::bytes::text_lossy(self.data.as_slice()))
    }

    /// Returns the stored boolean data in its one- or four-byte forms.
    #[must_use]
    pub fn bool(&self) -> Option<bool> {
        match self.data.as_slice() {
            [value] => Some(*value != 0),
            bytes => Some(i32::from_le_bytes(bytes.try_into().ok()?) != 0),
        }
    }

    /// Decodes the stored data according to its editor-ID prefix.
    #[must_use]
    pub fn value(&self) -> Option<GameSettingValue> {
        Some(match self.kind()? {
            GameSettingKind::Bool => GameSettingValue::Bool {
                value: self.bool()?,
            },
            GameSettingKind::Char | GameSettingKind::Short | GameSettingKind::Int => {
                GameSettingValue::Int { value: self.int()? }
            }
            GameSettingKind::Unsigned => {
                let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;

                GameSettingValue::Unsigned {
                    value: u32::from_le_bytes(bytes),
                }
            }
            GameSettingKind::Float => GameSettingValue::Float {
                value: self.float()?,
            },
            GameSettingKind::String => GameSettingValue::String {
                value: self.string()?,
            },
            GameSettingKind::Other => return None,
        })
    }

    /// Writes one typed value when it matches the setting's editor-ID type.
    pub fn set_value(&mut self, value: GameSettingValue) -> bool {
        let raw = match (self.kind(), value) {
            (Some(GameSettingKind::Bool), GameSettingValue::Bool { value }) => {
                if self.data.len() == 1 {
                    vec![u8::from(value)]
                } else {
                    i32::from(value).to_le_bytes().to_vec()
                }
            }
            (
                Some(GameSettingKind::Char | GameSettingKind::Short | GameSettingKind::Int),
                GameSettingValue::Int { value },
            ) => value.to_le_bytes().to_vec(),
            (Some(GameSettingKind::Unsigned), GameSettingValue::Unsigned { value }) => {
                value.to_le_bytes().to_vec()
            }
            (Some(GameSettingKind::Float), GameSettingValue::Float { value }) => {
                value.to_le_bytes().to_vec()
            }
            (Some(GameSettingKind::String), GameSettingValue::String { value }) => {
                value.into_bytes()
            }
            _ => return false,
        };

        self.data = raw;

        true
    }

    /// Parses console text according to the setting's existing type and writes it.
    ///
    /// Returns the written value, or `None` for an unsupported setting type.
    pub fn assign_text(&mut self, text: &str) -> Option<GameSettingValue> {
        let value = match self.kind()? {
            GameSettingKind::Bool => GameSettingValue::Bool {
                value: parse_bool_text(text),
            },
            GameSettingKind::Char | GameSettingKind::Short | GameSettingKind::Int => {
                GameSettingValue::Int {
                    value: text.trim().parse().unwrap_or(0),
                }
            }
            GameSettingKind::Unsigned => GameSettingValue::Unsigned {
                value: text.trim().parse().unwrap_or(0),
            },
            GameSettingKind::Float => GameSettingValue::Float {
                value: text.trim().parse().unwrap_or(0.0),
            },
            GameSettingKind::String => GameSettingValue::String {
                value: text.to_string(),
            },
            GameSettingKind::Other => return None,
        };

        self.set_value(value.clone());

        Some(value)
    }
}

/// Parses retail bool assignment text, accepting non-zero integers and true/false.
fn parse_bool_text(text: &str) -> bool {
    let text = text.trim();

    text.eq_ignore_ascii_case("true") || text.parse::<i32>().is_ok_and(|value| value != 0)
}

/// Scalar kind selected by a `GLOB` record's `FNAM` marker.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GlobalKind {
    /// Signed short integer (`s`).
    Short,

    /// Signed long integer (`l`).
    Long,

    /// Single-precision float (`f`).
    #[default]
    Float,

    /// Unsupported `FNAM` marker.
    Other,
}

impl GlobalKind {
    /// Maps the `FNAM` type byte to a global kind.
    #[must_use]
    pub const fn from_marker(marker: u8) -> Self {
        match marker {
            b's' => Self::Short,
            b'l' => Self::Long,
            b'f' => Self::Float,
            _ => Self::Other,
        }
    }

    /// Formats one live value as console `ShowVars` text for this kind.
    ///
    /// Returns `None` for unsupported global types.
    #[must_use]
    pub fn display_text(self, value: f32) -> Option<String> {
        Some(match self {
            Self::Short => ((value.trunc() as i32) as i16).to_string(),
            Self::Long => (value.trunc() as i32).to_string(),
            Self::Float => format!("{:.4}", f64::from(value)),
            Self::Other => return None,
        })
    }
}

/// Editor ID and live scalar value stored by a global record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlobalData {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Numeric amount from `FLTV`.
    pub value: f32,
}

/// Fields decoded from a `GLOB` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Global {
    /// Scalar type marker from `FNAM`.
    pub kind: GlobalKind,

    /// Editor ID and value from `EDID` and `FLTV`.
    pub data: GlobalData,
}

impl Deref for Global {
    type Target = GlobalData;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for Global {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl Global {
    /// Decodes a `GLOB` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut global = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => global.data.editor_id = Some(text(signature, data)?),
                FNAM => global.kind = GlobalKind::from_marker(flag(data)),
                FLTV => global.data.value = f32_value(signature, data)?,
                _ => {}
            }
        }

        Ok(global)
    }
}
