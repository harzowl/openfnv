//! Game-setting records from `FalloutNV.esm`.

use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, text};
use crate::error::Result;
use crate::signature::{DATA, EDID, FLTV};

/// Fields decoded from a `GMST` record.
///
/// The payload is kept as stored bytes because the editor-ID prefix selects
/// whether the setting is a float, integer or string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameSetting {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Raw payload from `DATA`.
    pub data: Vec<u8>,
}

impl GameSetting {
    /// Decodes a `GMST` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut setting = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => setting.editor_id = Some(text(signature, data)?),
                DATA => setting.data = data.to_vec(),
                _ => {}
            }
        }

        Ok(setting)
    }

    /// Returns the stored value when the payload is a four-byte float.
    #[must_use]
    pub fn float(&self) -> Option<f32> {
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;

        Some(f32::from_le_bytes(bytes))
    }

    /// Returns the stored value when the payload is a four-byte integer.
    #[must_use]
    pub fn int(&self) -> Option<i32> {
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;

        Some(i32::from_le_bytes(bytes))
    }
}

/// Fields decoded from a `GLOB` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Global {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Value from `FLTV`.
    pub value: f32,
}

impl Global {
    /// Decodes a `GLOB` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut global = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => global.editor_id = Some(text(signature, data)?),
                FLTV => global.value = f32_value(signature, data)?,
                _ => {}
            }
        }

        Ok(global)
    }
}
