//! Actor, faction, race, class, perk and voice-type components on the world.

use std::collections::HashMap;

use openfnv_core::FormId;
use openfnv_data::{
    ActorBase, Class, Eyes, Faction, FactionRelation, Hair, Perk, Race, RecordKind, VoiceType,
};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

/// Actor base, faction, race and class tables keyed by form handle.
#[derive(Default)]
pub(crate) struct ActorBaseTables {
    /// Actor base records keyed by form.
    pub(crate) actor_bases: HashMap<FormHandle, ActorBase>,

    /// Faction records keyed by form.
    pub(crate) factions: HashMap<FormHandle, Faction>,

    /// Race records keyed by form.
    pub(crate) races: HashMap<FormHandle, Race>,

    /// Class records keyed by form.
    pub(crate) classes: HashMap<FormHandle, Class>,
}

/// Perk, voice and appearance tables keyed by form handle.
#[derive(Default)]
pub(crate) struct ActorDetailTables {
    /// Perk records keyed by form.
    pub(crate) perks: HashMap<FormHandle, Perk>,

    /// Voice-type records keyed by form.
    pub(crate) voice_types: HashMap<FormHandle, VoiceType>,

    /// Hair style records keyed by form.
    pub(crate) hairs: HashMap<FormHandle, Hair>,

    /// Eye colour records keyed by form.
    pub(crate) eyes: HashMap<FormHandle, Eyes>,
}

/// Actor-related component tables keyed by form handle.
#[derive(Default)]
pub(crate) struct ActorComponents {
    /// Actor base, faction, race and class tables.
    pub(crate) bases: ActorBaseTables,

    /// Perk, voice and appearance tables.
    pub(crate) details: ActorDetailTables,
}

impl World {
    /// Stores actor configuration decoded from an `NPC_` or `CREA` record.
    pub fn set_actor_base(&mut self, form: FormHandle, value: ActorBase) -> Result<()> {
        self.require_kind(form, RecordKind::ActorBase)?;
        self.actors.bases.actor_bases.insert(form, value);

        Ok(())
    }

    /// Returns an actor base record by resolved FormID.
    #[must_use]
    pub fn actor_base_by_form(&self, form: FormId) -> Option<&ActorBase> {
        let handle = self.form(form)?;

        self.actors.bases.actor_bases.get(&handle)
    }

    /// Updates one loaded actor base's essential flag in place.
    ///
    /// Returns whether the form was a loaded actor base.
    pub fn set_actor_base_essential(&mut self, form: FormId, essential: bool) -> bool {
        let Some(handle) = self.form(form) else {
            return false;
        };
        let Some(actor) = self.actors.bases.actor_bases.get_mut(&handle) else {
            return false;
        };

        actor.set_essential(essential);

        true
    }

    /// Stores one decoded `FACT` component.
    pub fn set_faction(&mut self, form: FormHandle, value: Faction) -> Result<()> {
        self.require_kind(form, RecordKind::Faction)?;
        self.actors.bases.factions.insert(form, value);

        Ok(())
    }

    /// Returns a faction record by resolved FormID.
    #[must_use]
    pub fn faction_by_form(&self, form: FormId) -> Option<&Faction> {
        let handle = self.form(form)?;

        self.actors.bases.factions.get(&handle)
    }

    /// Returns whether one loaded form is a faction record.
    #[must_use]
    pub fn is_faction(&self, form: FormId) -> bool {
        self.faction_by_form(form).is_some()
    }

    /// Stores one decoded `RACE` component.
    pub fn set_race(&mut self, form: FormHandle, value: Race) -> Result<()> {
        self.require_kind(form, RecordKind::Race)?;
        self.actors.bases.races.insert(form, value);

        Ok(())
    }

    /// Returns a race record by resolved FormID.
    #[must_use]
    pub fn race_by_form(&self, form: FormId) -> Option<&Race> {
        let handle = self.form(form)?;

        self.actors.bases.races.get(&handle)
    }

    /// Returns whether one loaded form is a race record.
    #[must_use]
    pub fn is_race(&self, form: FormId) -> bool {
        self.race_by_form(form).is_some()
    }

    /// Stores one decoded `CLAS` component.
    pub fn set_class(&mut self, form: FormHandle, value: Class) -> Result<()> {
        self.require_kind(form, RecordKind::Class)?;
        self.actors.bases.classes.insert(form, value);

        Ok(())
    }

    /// Returns a class record by resolved FormID.
    #[must_use]
    pub fn class_by_form(&self, form: FormId) -> Option<&Class> {
        let handle = self.form(form)?;

        self.actors.bases.classes.get(&handle)
    }

    /// Returns whether one loaded form is a class record.
    #[must_use]
    pub fn is_class(&self, form: FormId) -> bool {
        self.class_by_form(form).is_some()
    }

    /// Stores one decoded `PERK` component.
    pub fn set_perk(&mut self, form: FormHandle, value: Perk) -> Result<()> {
        self.require_kind(form, RecordKind::Perk)?;
        self.actors.details.perks.insert(form, value);

        Ok(())
    }

    /// Returns a perk record by resolved FormID.
    #[must_use]
    pub fn perk_by_form(&self, form: FormId) -> Option<&Perk> {
        let handle = self.form(form)?;

        self.actors.details.perks.get(&handle)
    }

    /// Stores one decoded `VTYP` component.
    pub fn set_voice_type(&mut self, form: FormHandle, value: VoiceType) -> Result<()> {
        self.require_kind(form, RecordKind::VoiceType)?;
        self.actors.details.voice_types.insert(form, value);

        Ok(())
    }

    /// Returns a voice-type record by resolved FormID.
    #[must_use]
    pub fn voice_type_by_form(&self, form: FormId) -> Option<&VoiceType> {
        let handle = self.form(form)?;

        self.actors.details.voice_types.get(&handle)
    }

    /// Stores one decoded `HAIR` component.
    pub fn set_hair(&mut self, form: FormHandle, value: Hair) -> Result<()> {
        self.require_kind(form, RecordKind::Hair)?;
        self.actors.details.hairs.insert(form, value);

        Ok(())
    }

    /// Returns a hair style record by resolved FormID.
    #[must_use]
    pub fn hair_by_form(&self, form: FormId) -> Option<&Hair> {
        let handle = self.form(form)?;

        self.actors.details.hairs.get(&handle)
    }

    /// Stores one decoded `EYES` component.
    pub fn set_eyes(&mut self, form: FormHandle, value: Eyes) -> Result<()> {
        self.require_kind(form, RecordKind::Eyes)?;
        self.actors.details.eyes.insert(form, value);

        Ok(())
    }

    /// Returns an eye colour record by resolved FormID.
    #[must_use]
    pub fn eyes_by_form(&self, form: FormId) -> Option<&Eyes> {
        let handle = self.form(form)?;

        self.actors.details.eyes.get(&handle)
    }

    /// Returns the actor base form behind a placed reference.
    #[must_use]
    pub fn reference_actor_base(&self, form: FormId) -> Option<FormId> {
        let base = self.reference_base(form)?;

        self.actor_base_by_form(base).map(|_| base)
    }

    /// Returns whether a placed reference has an `NPC_` or `CREA` base.
    #[must_use]
    pub fn reference_is_actor(&self, form: FormId) -> bool {
        self.reference_actor_base(form).is_some()
    }

    /// Returns a reference's base actor record when it is an actor.
    #[must_use]
    pub fn reference_actor(&self, form: FormId) -> Option<&ActorBase> {
        let base = self.reference_actor_base(form)?;

        self.actor_base_by_form(base)
    }

    /// Returns a faction's reaction toward another faction from record data.
    #[must_use]
    pub fn faction_record_relation(
        &self,
        faction: FormId,
        target: FormId,
    ) -> Option<FactionRelation> {
        self.faction_by_form(faction)?.relation(target)
    }
}

/// One playable race form paired with its loaded race data.
#[derive(Clone, Copy)]
pub struct PlayableRace<'a> {
    /// Resolved FormID of the playable race record.
    pub form: FormId,

    /// Loaded race data holding the display name and appearance options.
    pub race: &'a Race,
}

/// One playable non-hidden trait perk paired with its loaded perk data.
#[derive(Clone, Copy)]
pub struct TraitPerk<'a> {
    /// Resolved FormID of the trait perk record.
    pub form: FormId,

    /// Loaded perk data holding the trait display metadata.
    pub perk: &'a Perk,
}

impl World {
    /// Returns every playable race in form insertion order.
    #[must_use]
    pub fn playable_races(&self) -> Vec<PlayableRace<'_>> {
        let mut rows = Vec::new();

        for (handle, race) in &self.actors.bases.races {
            if race.is_playable()
                && let Some(form) = self.form_data(*handle)
            {
                rows.push(PlayableRace {
                    form: form.id(),
                    race,
                });
            }
        }

        rows.sort_by_key(|entry| entry.form.raw());

        rows
    }

    /// Returns every playable non-hidden trait perk in form insertion order.
    #[must_use]
    pub fn trait_perks(&self) -> Vec<TraitPerk<'_>> {
        let mut rows = Vec::new();

        for (handle, perk) in &self.actors.details.perks {
            if perk.is_trait
                && perk.is_playable
                && !perk.is_hidden
                && let Some(form) = self.form_data(*handle)
            {
                rows.push(TraitPerk {
                    form: form.id(),
                    perk,
                });
            }
        }

        rows.sort_by_key(|entry| entry.form.raw());

        rows
    }
}
