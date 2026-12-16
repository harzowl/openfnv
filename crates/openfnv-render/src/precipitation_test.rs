//! Temporary explicit precipitation model override for visual testing.
//!
//! The real activation is script-driven; until scripted weather activators
//! land this mirrors the known add-on near/far pair and pitch thresholds as a
//! stand-in. Do not treat these constants as the eventual data path.
// TODO(#355): remove with scripted weather activators.

use bevy::prelude::Resource;

/// Retail add-on precipitation models used by the explicit test path.
///
/// The scripted rain uses the near model and the surrounding far ring model
/// together; the ring alone has a central gap around the player.
/// Near rain model used while looking level.
const RAIN_NEAR: &str = "meshes\\nvdlc02\\sky\\nvdlc02rain.nif";

/// Far ring rain model used while looking level.
const RAIN_FAR: &str = "meshes\\nvdlc02\\sky\\nvdlc02rain2.nif";

/// Near rain model used while looking steeply up or down.
const RAIN_UP_NEAR: &str = "meshes\\nvdlc02\\sky\\nvdlc02rainup.nif";

/// Far ring rain model used while looking steeply up or down.
const RAIN_UP_FAR: &str = "meshes\\nvdlc02\\sky\\nvdlc02rainup2.nif";

/// Toggles the forced precipitation pair used to test the precipitation path.
///
/// Retail weather records do not carry a precipitation model and the scripted
/// weather activators are not present yet, so the debug panel can temporarily
/// override the active rain with the retail add-on near and far models.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PrecipitationTest {
    /// Whether the test pair is active.
    active: bool,
}

impl PrecipitationTest {
    /// Toggles the test pair on or off.
    pub fn cycle(&mut self) {
        self.active = !self.active;
    }

    /// Returns the near and far models to display at the given camera pitch.
    ///
    /// The retail script swaps both near and far rain models to their upward
    /// variants below -40 degrees or above 50 degrees.
    #[must_use]
    pub fn paths_for_pitch(&self, pitch_degrees: f32) -> Option<[&'static str; 2]> {
        if !self.active {
            return None;
        }

        // Script thresholds in degrees; verified against the Honest Hearts
        // script source, but the script itself is not executed yet.
        let upward = pitch_degrees < -40.0 || pitch_degrees > 50.0;

        Some(if upward {
            [RAIN_UP_NEAR, RAIN_UP_FAR]
        } else {
            [RAIN_NEAR, RAIN_FAR]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_toggles_the_pair_and_back_off() {
        let mut test = PrecipitationTest::default();

        assert_eq!(test.paths_for_pitch(0.0), None);

        test.cycle();
        assert_eq!(test.paths_for_pitch(0.0), Some([RAIN_NEAR, RAIN_FAR]));

        test.cycle();
        assert_eq!(test.paths_for_pitch(0.0), None);
    }

    #[test]
    fn pitch_swaps_both_near_and_far_models() {
        let mut test = PrecipitationTest::default();
        test.cycle();

        assert_eq!(test.paths_for_pitch(-40.0), Some([RAIN_NEAR, RAIN_FAR]));
        assert_eq!(test.paths_for_pitch(50.0), Some([RAIN_NEAR, RAIN_FAR]));
        assert_eq!(
            test.paths_for_pitch(-40.1),
            Some([RAIN_UP_NEAR, RAIN_UP_FAR])
        );
        assert_eq!(
            test.paths_for_pitch(50.1),
            Some([RAIN_UP_NEAR, RAIN_UP_FAR])
        );
    }
}
