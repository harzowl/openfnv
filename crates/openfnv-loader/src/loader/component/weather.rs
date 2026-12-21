//! Weather, climate and region component handlers.

use openfnv_data::{Climate, Region, Weather};

use crate::error::Result;
use crate::loader::{component::ComponentLoad, components};

impl ComponentLoad<'_> {
    /// Decodes a weather record and resolves its modifier and sound links.
    pub(super) fn load_weather(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Weather::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        for modifier in data.image_space_modifiers.iter_mut() {
            *modifier = self.resolve_link(*modifier)?;
        }

        for sound in &mut data.sounds {
            sound.sound = self.resolve(sound.sound)?;
        }

        self.world.set_weather(self.form, data)?;

        Ok(())
    }

    /// Decodes a climate record and resolves its weather list.
    pub(super) fn load_climate(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Climate::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        components::resolve_weathers(self.plugin, self.load_order, &mut data.weathers)?;
        self.world.set_climate(self.form, data)?;

        Ok(())
    }

    /// Decodes a region and resolves its worldspace and weather links.
    pub(super) fn load_region(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Region::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        data.worldspace = self.resolve_link(data.worldspace)?;
        components::resolve_weathers(self.plugin, self.load_order, &mut data.weathers)?;

        for reference in &mut data.imposter_refs {
            *reference = self.resolve(*reference)?;
        }

        self.world.set_region(self.form, data)?;

        Ok(())
    }
}
