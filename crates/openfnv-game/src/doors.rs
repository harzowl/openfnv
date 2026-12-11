//! Load doors and their activation requests.

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::ReferenceTeleport;

/// A load door anchored at a reference.
#[derive(Debug, Clone, Component)]
pub struct DoorEntity {
    /// The reference FormID.
    pub reference: FormId,

    /// The display label from the base record.
    pub label: String,

    /// The destination from `XTEL`.
    pub teleport: ReferenceTeleport,
}

/// Requests a cell transition through one door.
#[derive(Debug, Clone, Message)]
pub struct DoorActivation {
    /// The door reference that was activated.
    pub reference: FormId,

    /// The door's display label.
    pub label: String,

    /// The destination from `XTEL`.
    pub teleport: ReferenceTeleport,
}
