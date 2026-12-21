//! Engine form-type codes and four-character record signatures.

use openfnv_core::FormId;
use openfnv_data::RecordKind;

use crate::error::{Result, WorldError};
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Rejects stale handles and kinds that would not accept the component.
    pub(crate) fn require_kind(&self, form: FormHandle, expected: RecordKind) -> Result<()> {
        let value = self.forms.get(form).ok_or(WorldError::StaleForm)?;

        if value.kind() != expected {
            return Err(WorldError::WrongKind {
                expected,
                actual: value.kind(),
            });
        }

        Ok(())
    }

    /// Rejects stale handles and records that are not placed references.
    pub(crate) fn require_reference_kind(&self, form: FormHandle) -> Result<()> {
        let value = self.forms.get(form).ok_or(WorldError::StaleForm)?;

        if !value.kind().is_reference() {
            return Err(WorldError::WrongKind {
                expected: RecordKind::Reference,
                actual: value.kind(),
            });
        }

        Ok(())
    }

    /// Returns the engine form-type code for one loaded form.
    #[must_use]
    pub fn form_type_id(&self, form: FormId) -> Option<u32> {
        let handle = self.form(form)?;

        self.form_type_for_handle(handle)
    }

    /// Returns the four-character record signature for one loaded form.
    #[must_use]
    pub fn form_type_signature(&self, form: FormId) -> Option<&'static str> {
        let handle = self.form(form)?;
        let value = self.form_data(handle)?;

        if value.kind() == RecordKind::Item {
            let bytes = self
                .item_data(handle)
                .map(|item| item.kind.signature().to_raw_u32().to_le_bytes())?;

            return signature_text(&bytes);
        }

        Some(record_signature(value.kind()))
    }

    /// Returns the form-type code for one form handle.
    pub(crate) fn form_type_for_handle(&self, handle: crate::form::FormHandle) -> Option<u32> {
        let value = self.form_data(handle)?;

        if value.kind() == RecordKind::Item {
            return Some(
                self.item_data(handle)
                    .map_or(31, |item| item.kind.form_type()),
            );
        }

        Some(record_form_type(value.kind()))
    }
}

/// Maps a decoded record kind to its New Vegas form-type code.
const fn record_form_type(kind: RecordKind) -> u32 {
    match kind {
        RecordKind::Static => 32,
        RecordKind::StaticCollection => 33,
        RecordKind::Door => 28,
        RecordKind::Activator => 21,
        RecordKind::Water => 78,
        RecordKind::Weather => 53,
        RecordKind::Climate => 54,
        RecordKind::Region => 55,
        RecordKind::Global => 6,
        RecordKind::FormList => 85,
        RecordKind::LeveledItem => 52,
        RecordKind::ArmorAddon => 96,
        RecordKind::ActorBase => 42,
        RecordKind::Faction => 8,
        RecordKind::Race => 12,
        RecordKind::Hair => 10,
        RecordKind::Eyes => 11,
        RecordKind::Class => 7,
        RecordKind::Perk => 86,
        RecordKind::VoiceType => 93,
        RecordKind::Item => 31,
        RecordKind::GameSetting => 3,
        RecordKind::ImageSpaceModifier => 84,
        RecordKind::ImageSpace => 83,
        RecordKind::Worldspace => 65,
        RecordKind::Cell => 57,
        RecordKind::Reference => 58,
        RecordKind::ActorReference => 59,
        RecordKind::CreatureReference => 60,
        RecordKind::Landscape => 66,
        RecordKind::LandTexture => 18,
        RecordKind::TextureSet => 4,
        RecordKind::Script => 17,
        RecordKind::Quest => 71,
        RecordKind::Dialogue => 35,
        RecordKind::DialogueInfo => 54,
        RecordKind::Message => 37,
        RecordKind::Other => 0,
    }
}

/// Returns the four-character signature for a record kind.
const fn record_signature(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Static => "STAT",
        RecordKind::StaticCollection => "SCOL",
        RecordKind::Door => "DOOR",
        RecordKind::Activator => "ACTI",
        RecordKind::Water => "WATR",
        RecordKind::Weather => "WTHR",
        RecordKind::Climate => "CLMT",
        RecordKind::Region => "REGN",
        RecordKind::Global => "GLOB",
        RecordKind::FormList => "FLST",
        RecordKind::LeveledItem => "LVLI",
        RecordKind::ArmorAddon => "ARMA",
        RecordKind::ActorBase => "NPC_",
        RecordKind::Faction => "FACT",
        RecordKind::Race => "RACE",
        RecordKind::Hair => "HAIR",
        RecordKind::Eyes => "EYES",
        RecordKind::Class => "CLAS",
        RecordKind::Perk => "PERK",
        RecordKind::VoiceType => "VTYP",
        RecordKind::Item => "MISC",
        RecordKind::GameSetting => "GMST",
        RecordKind::ImageSpaceModifier => "IMAD",
        RecordKind::ImageSpace => "IMGS",
        RecordKind::Worldspace => "WRLD",
        RecordKind::Cell => "CELL",
        RecordKind::Reference => "REFR",
        RecordKind::ActorReference => "ACHR",
        RecordKind::CreatureReference => "ACRE",
        RecordKind::Landscape => "LAND",
        RecordKind::LandTexture => "LTEX",
        RecordKind::TextureSet => "TXST",
        RecordKind::Script => "SCPT",
        RecordKind::Quest => "QUST",
        RecordKind::Dialogue => "DIAL",
        RecordKind::DialogueInfo => "INFO",
        RecordKind::Message => "MESG",
        RecordKind::Other => "NONE",
    }
}

/// Returns the static record name for a known item-body signature.
fn signature_text(bytes: &[u8]) -> Option<&'static str> {
    Some(match bytes {
        [b'A', b'R', b'M', b'O'] => "ARMO",
        [b'B', b'O', b'O', b'K'] => "BOOK",
        [b'C', b'O', b'N', b'T'] => "CONT",
        [b'I', b'N', b'G', b'R'] => "INGR",
        [b'M', b'I', b'S', b'C'] => "MISC",
        [b'W', b'E', b'A', b'P'] => "WEAP",
        [b'A', b'M', b'M', b'O'] => "AMMO",
        [b'K', b'E', b'Y', b'M'] => "KEYM",
        [b'A', b'L', b'C', b'H'] => "ALCH",
        [b'N', b'O', b'T', b'E'] => "NOTE",
        [b'I', b'M', b'O', b'D'] => "IMOD",
        [b'C', b'M', b'N', b'Y'] => "CMNY",
        [b'C', b'C', b'R', b'D'] => "CCRD",
        [b'L', b'I', b'G', b'H'] => "LIGH",
        [b'C', b'H', b'I', b'P'] => "CHIP",
        _ => return None,
    })
}
