//! Session bridge that drives compiled quest scripts and lists active activators.

use openfnv_obscript::ScriptView;

use crate::ActiveActivator;

use super::Session;
use super::access::player_rotation;

impl Session {
    /// Runs the due quest scripts for one host frame.
    pub(super) fn update_scripts(&mut self, delta: f32) {
        let Some(position) = self.physics.character_position(&self.character) else {
            return;
        };
        let feet = [
            position[0],
            position[1],
            position[2] - self.character.center_height(),
        ];
        let rotation = player_rotation(self.rotation);
        let interior = self.worldspace.is_none();
        let raining = self.weather.is_raining(&self.world);
        let view = ScriptView {
            feet,
            rotation,
            interior,
            raining,
        };

        self.script.update(&self.world, delta, &view);
    }

    /// Updates the default quest script delay from settings.
    pub fn set_quest_script_delay(&mut self, seconds: f32) {
        self.script.set_default_delay(seconds);
    }

    /// Returns activator references enabled by scripts for precipitation rendering.
    #[must_use]
    pub fn active_weather_activators(&self) -> Vec<ActiveActivator> {
        self.script.active_activators(&self.world)
    }
}
