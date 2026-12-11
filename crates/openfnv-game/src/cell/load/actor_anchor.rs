//! Spawns the handoff anchor for a placed creature.

use bevy::prelude::*;
use openfnv_formats::esm::{Creature, Reference, ReferencePlacement};

use super::super::static_models::reference_transform;
use super::model::ReferenceSpawn;
use crate::ActorAnchor;

/// Spawns the anchor combat attaches a placed creature to.
pub(super) fn spawn(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: ReferencePlacement,
    creature: Creature,
) {
    commands.spawn((
        ActorAnchor {
            reference: reference.form_id,
            creature,
        },
        reference_transform(reference, placement),
        Visibility::Inherited,
        ChildOf(spawn.parent),
    ));
}
