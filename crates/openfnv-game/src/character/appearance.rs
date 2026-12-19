//! Appearance preset selections committed in the Reflectron screen.

use openfnv_core::FormId;
use openfnv_data::ByteRgba;

/// Committed appearance selections from the Reflectron preset screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    /// Selected face preset index.
    pub face_preset: u16,

    /// Selected hair style form.
    pub hair_style: Option<FormId>,

    /// Hair color RGB; alpha is unused and kept opaque.
    pub hair_color: ByteRgba,

    /// Selected eye color form.
    pub eye_color: Option<FormId>,

    /// Selected skin tone index.
    pub skin_tone: u8,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            face_preset: 0,
            hair_style: None,
            hair_color: ByteRgba {
                red: 84,
                green: 70,
                blue: 46,
                alpha: 255,
            },
            eye_color: None,
            skin_tone: 0,
        }
    }
}
