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
use crate::loader::Loader;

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

    /// Form handle that owns the decoded component.
    pub(crate) form: FormHandle,

    /// Resolved FormID of the record.
    pub(crate) id: FormId,

    /// Batch counters updated by deferred or skipped records.
    pub(crate) stats: &'a mut LoadStats,
}

impl ComponentLoad<'_> {
    /// Reads every subrecord of the current record.
    pub(crate) fn subrecords(&self) -> Result<Vec<Subrecord>> {
        Ok(self.plugin.subrecords(self.info)?)
    }

    /// Resolves a file-local FormID through the current plugin and load order.
    pub(crate) fn resolve(&self, id: FormId) -> Result<FormId> {
        Loader::resolve(self.plugin, self.load_order, id)
    }

    /// Resolves an optional file-local FormID link.
    pub(crate) fn resolve_link(&self, id: Option<FormId>) -> Result<Option<FormId>> {
        id.map(|id| self.resolve(id)).transpose()
    }
}

/// Routes one decoded record kind to its owning component handler.
pub(crate) fn load(context: &mut ComponentLoad<'_>, kind: RecordKind) -> Result<()> {
    match kind {
        RecordKind::Static
        | RecordKind::Door
        | RecordKind::Activator
        | RecordKind::TalkingActivator
        | RecordKind::Terminal
        | RecordKind::PlaceableWater
        | RecordKind::Tree => {
            terrain::load_static(context)?;
        }
        RecordKind::Furniture => terrain::load_furniture(context)?,
        RecordKind::StaticCollection => terrain::load_static_collection(context)?,
        RecordKind::Worldspace => terrain::load_worldspace(context)?,
        RecordKind::Weather => weather::load_weather(context)?,
        RecordKind::Climate => weather::load_climate(context)?,
        RecordKind::Region => weather::load_region(context)?,
        RecordKind::Global => data::load_global(context)?,
        RecordKind::FormList => data::load_form_list(context)?,
        RecordKind::LeveledItem => data::load_leveled_item(context)?,
        RecordKind::ArmorAddon => data::load_armor_addon(context)?,
        RecordKind::ActorBase => data::load_actor_base(context)?,
        RecordKind::Faction => data::load_faction(context)?,
        RecordKind::Race => data::load_race(context)?,
        RecordKind::Hair => data::load_hair(context)?,
        RecordKind::Eyes => data::load_eyes(context)?,
        RecordKind::Class => data::load_class(context)?,
        RecordKind::Perk => data::load_perk(context)?,
        RecordKind::VoiceType => data::load_voice_type(context)?,
        RecordKind::Idle => data::load_idle(context)?,
        RecordKind::Package => data::load_package(context)?,
        RecordKind::Item => data::load_item(context)?,
        RecordKind::GameSetting => data::load_game_setting(context)?,
        RecordKind::ImageSpaceModifier => data::load_image_space_modifier(context)?,
        RecordKind::ImageSpace => data::load_image_space(context)?,
        RecordKind::Cell => terrain::load_cell(context)?,
        RecordKind::Landscape => terrain::load_landscape(context)?,
        RecordKind::LandTexture => terrain::load_land_texture(context)?,
        RecordKind::TextureSet => terrain::load_texture_set(context)?,
        RecordKind::Script => script::load_script(context)?,
        RecordKind::Quest => script::load_quest(context)?,
        RecordKind::Dialogue => script::load_dialogue(context)?,
        RecordKind::DialogueInfo => script::load_dialogue_info(context)?,
        RecordKind::Message => script::load_message(context)?,
        RecordKind::Water
        | RecordKind::Reference
        | RecordKind::ActorReference
        | RecordKind::CreatureReference
        | RecordKind::Other => {}
    }

    Ok(())
}
