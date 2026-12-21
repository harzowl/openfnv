//! Static, cell and terrain component handlers.

use openfnv_data::{Cell, LandTexture, Static, StaticCollection, TextureSet, Worldspace};

use crate::error::{LoadError, Result};
use crate::loader::component::ComponentLoad;
use crate::loader::{components, group};

impl ComponentLoad<'_> {
    /// Decodes and stores a static, door or activator model component.
    pub(super) fn load_static(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Static::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        data.script = self.resolve_link(data.script)?;
        self.world.set_static(self.form, data)?;

        Ok(())
    }

    /// Decodes a static collection and resolves every part's base form.
    pub(super) fn load_static_collection(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = StaticCollection::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        for part in &mut data.parts {
            part.base = self.resolve(part.base)?;
        }

        self.world.set_static_collection(self.form, data)?;

        Ok(())
    }

    /// Decodes a worldspace and resolves its climate, image-space and parent links.
    pub(super) fn load_worldspace(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Worldspace::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        data.climate = self.resolve_link(data.climate)?;
        data.image_space = self.resolve_link(data.image_space)?;
        data.parent = self.resolve_link(data.parent)?;
        self.world.set_worldspace(self.form, data)?;

        Ok(())
    }

    /// Decodes a cell and resolves regions, links and its enclosing worldspace.
    pub(super) fn load_cell(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Cell::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        for region in &mut data.regions {
            *region = self.resolve(*region)?;
        }

        data.climate = self.resolve_link(data.climate)?;
        data.image_space = self.resolve_link(data.image_space)?;
        data.owner = self.resolve_link(data.owner)?;

        let worldspace = group::worldspace(self.plugin.groups(), self.info.group)
            .map(|label| self.resolve(label))
            .transpose()?
            .map(|worldspace| {
                self.world
                    .form(worldspace)
                    .ok_or(LoadError::MissingWorldspace {
                        cell: self.id,
                        worldspace,
                    })
            })
            .transpose()?;
        self.world.upsert_cell(self.form, data, worldspace)?;

        Ok(())
    }

    /// Decodes and attaches a landscape, counting corrupt streams as skips.
    pub(super) fn load_landscape(&mut self) -> Result<()> {
        let cell = crate::loader::cell_of(
            self.plugin,
            self.load_order,
            self.world,
            self.id,
            self.info.group,
        )?;
        let Ok(subrecords) = self.plugin.subrecords(self.info) else {
            self.stats.skipped_landscapes += 1;

            return Ok(());
        };
        let Some(data) = components::decode_landscape(&subrecords) else {
            self.stats.skipped_landscapes += 1;

            return Ok(());
        };
        let data = components::resolve_landscape(self.plugin, self.load_order, data)?;
        self.world.set_landscape(cell, data)?;
        self.stats.landscapes += 1;

        Ok(())
    }

    /// Decodes a land texture and resolves its texture-set link.
    pub(super) fn load_land_texture(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = LandTexture::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        data.texture_set = self.resolve_link(data.texture_set)?;
        self.world.set_land_texture(self.form, data)?;

        Ok(())
    }

    /// Reads diffuse and normal texture paths and attaches them to the form.
    pub(super) fn load_texture_set(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = TextureSet::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_texture_set(self.form, data)?;

        Ok(())
    }
}
