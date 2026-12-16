//! Temporary explicit precipitation model override for visual testing.
// TODO(#355): remove with scripted weather activators.

use bevy::prelude::Resource;

/// Retail add-on precipitation models used by the explicit test path.
const TEST_MODELS: [&str; 4] = [
    "meshes\\nvdlc02\\sky\\nvdlc02rain.nif",
    "meshes\\nvdlc02\\sky\\nvdlc02rain2.nif",
    "meshes\\nvdlc02\\sky\\nvdlc02rainup.nif",
    "meshes\\nvdlc02\\sky\\nvdlc02rainup2.nif",
];

/// Cycles the forced precipitation model used to test the precipitation path.
///
/// Retail weather records do not carry a precipitation model and the scripted
/// weather activators are not present yet, so the debug panel can temporarily
/// override the active model with a retail add-on rain model.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrecipitationTest {
    /// Selected test model, or `None` when no override is active.
    index: Option<usize>,
}

impl PrecipitationTest {
    /// Advances to the next test model, wrapping back to no override.
    pub fn cycle(&mut self) {
        self.index = match self.index {
            None => Some(0),
            Some(index) if index + 1 < TEST_MODELS.len() => Some(index + 1),
            Some(_) => None,
        };
    }

    /// Returns the forced model path while the override is active.
    #[must_use]
    pub fn path(&self) -> Option<&'static str> {
        self.index.and_then(|index| TEST_MODELS.get(index).copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_wraps_through_the_models_and_back_to_off() {
        let mut test = PrecipitationTest::default();

        assert_eq!(test.path(), None);

        for model in TEST_MODELS {
            test.cycle();
            assert_eq!(test.path(), Some(model));
        }

        test.cycle();
        assert_eq!(test.path(), None);
    }
}
