//! Per-record component handlers used by the loader dispatcher.

mod data;
mod script;
mod terrain;
mod weather;

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_esm::{LoadOrder, Plugin, RecordInfo, Subrecord};
use openfnv_world::{FormHandle, World};

use crate::LoadStats;
use crate::error::Result;

/// Form handle that owns one decoded component.
pub(crate) struct ComponentForm {
    /// Form handle that owns the decoded component.
    pub(crate) form: FormHandle,
}

/// Borrowed loading context passed to one record component handler.
pub(crate) struct ComponentLoad<'a> {
    /// Plugin currently being loaded.
    pub(crate) plugin: &'a Plugin,

    /// Active plugin load order.
    pub(crate) load_order: &'a LoadOrder,

    /// Runtime world receiving the decoded component.
    pub(crate) world: &'a mut World,

    /// Record metadata in the current plugin.
    pub(crate) info: &'a RecordInfo,

    /// Owning form handle wrapper.
    pub(crate) form_link: ComponentForm,

    /// Resolved FormID of the record.
    pub(crate) id: FormId,

    /// Batch counters updated by deferred or skipped records.
    pub(crate) stats: &'a mut LoadStats,
}

impl std::ops::Deref for ComponentLoad<'_> {
    type Target = ComponentForm;

    fn deref(&self) -> &Self::Target {
        &self.form_link
    }
}

impl std::ops::DerefMut for ComponentLoad<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.form_link
    }
}

impl ComponentLoad<'_> {
    /// Reads every subrecord of the current record.
    pub(crate) fn subrecords(&self) -> Result<Vec<Subrecord>> {
        Ok(self.plugin.subrecords(self.info)?)
    }

    /// Resolves a file-local FormID through the current plugin and load order.
    pub(crate) fn resolve(&self, id: FormId) -> Result<FormId> {
        crate::loader::resolve(self.plugin, self.load_order, id)
    }

    /// Resolves an optional file-local FormID link.
    pub(crate) fn resolve_link(&self, id: Option<FormId>) -> Result<Option<FormId>> {
        id.map(|id| self.resolve(id)).transpose()
    }

    /// Routes one decoded record kind to its owning component handler.
    pub(crate) fn load(&mut self, kind: RecordKind) -> Result<()> {
        match kind {
            RecordKind::Static | RecordKind::Door | RecordKind::Activator => {
                self.load_static()?;
            }
            RecordKind::StaticCollection => self.load_static_collection()?,
            RecordKind::Worldspace => self.load_worldspace()?,
            RecordKind::Weather => self.load_weather()?,
            RecordKind::Climate => self.load_climate()?,
            RecordKind::Region => self.load_region()?,
            RecordKind::Global => self.load_global()?,
            RecordKind::FormList => self.load_form_list()?,
            RecordKind::LeveledItem => self.load_leveled_item()?,
            RecordKind::ArmorAddon => self.load_armor_addon()?,
            RecordKind::ActorBase => self.load_actor_base()?,
            RecordKind::Faction => self.load_faction()?,
            RecordKind::Race => self.load_race()?,
            RecordKind::Hair => self.load_hair()?,
            RecordKind::Eyes => self.load_eyes()?,
            RecordKind::Class => self.load_class()?,
            RecordKind::Perk => self.load_perk()?,
            RecordKind::VoiceType => self.load_voice_type()?,
            RecordKind::Item => self.load_item()?,
            RecordKind::GameSetting => self.load_game_setting()?,
            RecordKind::ImageSpaceModifier => self.load_image_space_modifier()?,
            RecordKind::ImageSpace => self.load_image_space()?,
            RecordKind::Cell => self.load_cell()?,
            RecordKind::Landscape => self.load_landscape()?,
            RecordKind::LandTexture => self.load_land_texture()?,
            RecordKind::TextureSet => self.load_texture_set()?,
            RecordKind::Script => self.load_script()?,
            RecordKind::Quest => self.load_quest()?,
            RecordKind::Dialogue => self.load_dialogue()?,
            RecordKind::DialogueInfo => self.load_dialogue_info()?,
            RecordKind::Message => self.load_message()?,
            RecordKind::Water
            | RecordKind::Reference
            | RecordKind::ActorReference
            | RecordKind::CreatureReference
            | RecordKind::Other => {}
        }

        Ok(())
    }
}
