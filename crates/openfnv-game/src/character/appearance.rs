//! Appearance preset selections committed in the Reflectron screen.

use std::ops::{Deref, DerefMut};

use openfnv_core::ByteRgba;
use openfnv_save::SavedAppearance;

/// Committed appearance selections from the Reflectron preset screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    /// Saved preset, hair and eye selections shared with the save boundary.
    saved: SavedAppearance,
}

impl Appearance {
    /// Builds the retail default Courier appearance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            saved: SavedAppearance {
                hair_color: ByteRgba {
                    red: 84,
                    green: 70,
                    blue: 46,
                    alpha: 255,
                },
                ..SavedAppearance::default()
            },
        }
    }
}

impl Default for Appearance {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for Appearance {
    type Target = SavedAppearance;

    fn deref(&self) -> &Self::Target {
        &self.saved
    }
}

impl DerefMut for Appearance {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.saved
    }
}

impl From<SavedAppearance> for Appearance {
    fn from(saved: SavedAppearance) -> Self {
        Self { saved }
    }
}

impl From<Appearance> for SavedAppearance {
    fn from(appearance: Appearance) -> Self {
        appearance.saved
    }
}
