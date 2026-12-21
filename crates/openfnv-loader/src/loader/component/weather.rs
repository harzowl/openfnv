//! Weather, climate and region component handlers.

use openfnv_data::{Climate, Region, Weather};

use crate::error::Result;
use crate::loader::component::ComponentLoad;
use crate::loader::components;

/// Decodes a weather record and resolves its modifier and sound links.
pub(super) fn load_weather(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Weather::decode(
        subrecords
            .iter()
            .map(openfnv_data::RecordField::from_subrecord),
    )?;

    for modifier in data.image_space_modifiers.iter_mut() {
        *modifier = context.resolve_link(*modifier)?;
    }

    for sound in &mut data.sounds {
        sound.sound = context.resolve(sound.sound)?;
    }

    context.world.set_weather(context.form, data)?;

    Ok(())
}

/// Decodes a climate record and resolves its weather list.
pub(super) fn load_climate(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Climate::decode(
        subrecords
            .iter()
            .map(openfnv_data::RecordField::from_subrecord),
    )?;
    components::resolve_weathers(context.plugin, context.load_order, &mut data.weathers)?;
    context.world.set_climate(context.form, data)?;

    Ok(())
}

/// Decodes a region and resolves its worldspace and weather links.
pub(super) fn load_region(context: &mut ComponentLoad<'_>) -> Result<()> {
    let subrecords = context.subrecords()?;
    let mut data = Region::decode(
        subrecords
            .iter()
            .map(openfnv_data::RecordField::from_subrecord),
    )?;
    data.worldspace = context.resolve_link(data.worldspace)?;
    components::resolve_weathers(context.plugin, context.load_order, &mut data.weathers)?;

    for reference in &mut data.imposter_refs {
        *reference = context.resolve(*reference)?;
    }

    context.world.set_region(context.form, data)?;

    Ok(())
}
