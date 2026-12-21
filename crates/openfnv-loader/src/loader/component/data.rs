//! Global, game-setting, item and image-space component handlers.

use openfnv_data::{
    ActorBase, ArmorAddon, Class, Eyes, Faction, FormList, GameSetting, Global, Hair, ImageSpace,
    ImageSpaceModifier, Item, ItemKind, LeveledItem, Perk, Race, VoiceType,
};

use crate::error::Result;
use crate::loader::component::ComponentLoad;

impl ComponentLoad<'_> {
    /// Decodes and stores a global scalar.
    pub(super) fn load_global(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = Global::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_global(self.form, data)?;

        Ok(())
    }

    /// Decodes one inventory item or container and resolves its contained item links.
    pub(super) fn load_item(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let Some(kind) = ItemKind::from_signature(self.info.signature) else {
            return Ok(());
        };
        let mut data = Item::builder()
            .kind(kind)
            .fields(
                subrecords
                    .iter()
                    .map(openfnv_data::RecordField::from_subrecord),
            )
            .build()?;

        for entry in &mut data.contained_items {
            entry.item = self.resolve(entry.item)?;

            if let Some(owner) = entry.owner {
                entry.owner = Some(self.resolve(owner)?);
            }
        }

        data.biped_model_list = self.resolve_link(data.biped_model_list)?;
        data.script = self.resolve_link(data.script)?;
        self.world.set_item(self.form, data)?;

        Ok(())
    }

    /// Decodes a form list and resolves its entry links.
    pub(super) fn load_form_list(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = FormList::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        for form in &mut data.forms {
            *form = self.resolve(*form)?;
        }

        self.world.set_form_list(self.form, data)?;

        Ok(())
    }

    /// Decodes a leveled item list and resolves its entry and global links.
    pub(super) fn load_leveled_item(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = LeveledItem::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        data.chance_global = self.resolve_link(data.chance_global)?;

        for candidate in &mut data.entries {
            candidate.item = self.resolve(candidate.item)?;

            if let Some(owner_form) = candidate.owner {
                candidate.owner = Some(self.resolve(owner_form)?);
            }
        }

        self.world.set_leveled_item(self.form, data)?;

        Ok(())
    }

    /// Decodes an armor addon display record.
    pub(super) fn load_armor_addon(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = ArmorAddon::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_armor_addon(self.form, data)?;

        Ok(())
    }

    /// Decodes `NPC_` or `CREA` actor data, resolves links and stores it.
    pub(super) fn load_actor_base(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = ActorBase::builder()
            .signature(self.info.signature)
            .records(
                subrecords
                    .iter()
                    .map(openfnv_data::RecordField::from_subrecord),
            )
            .build()?;
        data.attachments.script = self.resolve_link(data.attachments.script)?;
        data.relations.race = self.resolve_link(data.relations.race)?;
        data.relations.class = self.resolve_link(data.relations.class)?;
        data.relations.voice_type = self.resolve_link(data.relations.voice_type)?;
        data.relations.death_item = self.resolve_link(data.relations.death_item)?;
        data.attachments.template = self.resolve_link(data.attachments.template)?;
        data.attachments.hair = self.resolve_link(data.attachments.hair)?;
        data.attachments.eyes = self.resolve_link(data.attachments.eyes)?;

        for membership in &mut data.factions {
            membership.faction = self.resolve(membership.faction)?;
        }

        self.world.set_actor_base(self.form, data)?;

        Ok(())
    }

    /// Decodes a `FACT` record and resolves its relation factions.
    pub(super) fn load_faction(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Faction::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;

        for relation in &mut data.relations {
            relation.faction = self.resolve(relation.faction)?;
        }

        self.world.set_faction(self.form, data)?;

        Ok(())
    }

    /// Decodes a `RACE` record and resolves its default voice links.
    pub(super) fn load_race(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let mut data = Race::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        data.male_voice = self.resolve_link(data.male_voice)?;
        data.female_voice = self.resolve_link(data.female_voice)?;

        for hair in &mut data.hair_styles {
            *hair = self.resolve(*hair)?;
        }

        for eyes in &mut data.eye_colors {
            *eyes = self.resolve(*eyes)?;
        }

        self.world.set_race(self.form, data)?;

        Ok(())
    }

    /// Decodes a `HAIR` record and stores its model and names.
    pub(super) fn load_hair(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = Hair::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_hair(self.form, data)?;

        Ok(())
    }

    /// Decodes an `EYES` record and stores its texture and names.
    pub(super) fn load_eyes(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = Eyes::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_eyes(self.form, data)?;

        Ok(())
    }

    /// Decodes a `CLAS` record and stores its skills, flags and attributes.
    pub(super) fn load_class(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = Class::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_class(self.form, data)?;

        Ok(())
    }

    /// Decodes a `PERK` record and stores its rank and availability metadata.
    pub(super) fn load_perk(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = Perk::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_perk(self.form, data)?;

        Ok(())
    }

    /// Decodes a `VTYP` record and stores its dialogue flags.
    pub(super) fn load_voice_type(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = VoiceType::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_voice_type(self.form, data)?;

        Ok(())
    }

    /// Reads engine or gameplay setting subrecords and attaches them to the form.
    pub(super) fn load_game_setting(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = GameSetting::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_game_setting(self.form, data)?;

        Ok(())
    }

    /// Reads image-space modifier tracks and stores the form for weather lookups.
    pub(super) fn load_image_space_modifier(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = ImageSpaceModifier::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_image_space_modifier(self.form, data)?;

        Ok(())
    }

    /// Decodes and stores a base image-space block.
    pub(super) fn load_image_space(&mut self) -> Result<()> {
        let subrecords = self.subrecords()?;
        let data = ImageSpace::decode(
            subrecords
                .iter()
                .map(openfnv_data::RecordField::from_subrecord),
        )?;
        self.world.set_image_space(self.form, data)?;

        Ok(())
    }
}
