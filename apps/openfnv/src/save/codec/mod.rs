//! MessagePack codec for the own-format quicksave.
//!
//! The payload is serde-derived and uses named fields, so a field added with
//! `#[serde(default)]` still loads from an older save. Bump [`VERSION`] and add
//! a migration only when a field is removed or its meaning changes.

use anyhow::{Context, Result, bail};
use openfnv_game::PlayerAmmo;

use super::state::{SaveState, SavedItem};

/// Save file magic.
const MAGIC: &[u8; 8] = b"OPENFNV\0";

/// Wire-format version.
///
/// Additive fields do not change this. A breaking field change does.
const VERSION: u32 = 2;

/// Length of the magic and version header.
const HEADER_LEN: usize = MAGIC.len() + 4;

/// Largest accepted save file.
const MAX_SAVE_BYTES: usize = 64 * 1024 * 1024;

/// Encodes the save state as a MessagePack payload.
pub(crate) fn encode(state: &SaveState) -> Result<Vec<u8>> {
    validate(state)?;

    let payload = rmp_serde::to_vec_named(state).context("encode save")?;
    let mut bytes = Vec::with_capacity(HEADER_LEN + payload.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&payload);

    Ok(bytes)
}

/// Decodes a save state from a MessagePack payload.
pub(crate) fn decode(bytes: &[u8]) -> Result<SaveState> {
    if bytes.len() < HEADER_LEN {
        bail!("save is truncated");
    }

    if &bytes[..MAGIC.len()] != MAGIC {
        bail!("not an OpenFNV save");
    }

    if bytes.len() > MAX_SAVE_BYTES {
        bail!("save is too large");
    }

    let version = u32::from_le_bytes(
        bytes[MAGIC.len()..HEADER_LEN]
            .try_into()
            .context("save header is truncated")?,
    );

    if version != VERSION {
        bail!("unsupported save version {version}");
    }

    let state: SaveState = rmp_serde::from_slice(&bytes[HEADER_LEN..]).context("decode save")?;
    validate(&state)?;

    Ok(state)
}

/// Rejects non-finite or impossible values.
fn validate(state: &SaveState) -> Result<()> {
    if !state.position.is_finite() || !state.yaw.is_finite() || !state.pitch.is_finite() {
        bail!("save contains a non-finite transform");
    }

    if !state.health.current.is_finite() || !state.health.max.is_finite() || state.health.max <= 0.0
    {
        bail!("save contains invalid health");
    }

    validate_ammo(&state.ammo)?;
    validate_items(&state.inventory)?;

    for container in &state.containers {
        validate_items(&container.items)?;
    }

    for container in &state.detached {
        validate_items(&container.items)?;
    }

    for effect in &state.aid {
        if !effect.rate.is_finite() || !effect.remaining.is_finite() {
            bail!("save contains a non-finite aid effect");
        }

        if effect.rate < 0.0 || effect.remaining < 0.0 {
            bail!("save contains an invalid aid effect");
        }
    }

    if !state.clock.total_hours.is_finite()
        || !state.clock.hour.is_finite()
        || !state.clock.timescale.is_finite()
    {
        bail!("save contains an invalid clock");
    }

    for actor in &state.actors {
        if !actor.position.is_finite()
            || !actor.yaw.is_finite()
            || !actor.health.is_finite()
            || !actor.max_health.is_finite()
            || actor.max_health <= 0.0
        {
            bail!("save contains invalid actor state");
        }
    }

    Ok(())
}

/// Rejects an impossible item count.
fn validate_items(items: &[SavedItem]) -> Result<()> {
    if items.iter().any(|item| item.count <= 0) {
        bail!("save contains an invalid item count");
    }

    Ok(())
}

/// Rejects an impossible magazine.
fn validate_ammo(ammo: &PlayerAmmo) -> Result<()> {
    if ammo.magazine > ammo.capacity {
        bail!("save contains invalid ammo");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::prelude::Vec3;
    use openfnv_formats::FormId;
    use openfnv_game::{
        ActiveAidEffect, ActorSnapshot, CellCoord, MapSnapshot, PlayerAmmo, SeenSnapshot,
        WeaponState,
    };

    use super::super::state::*;
    use super::*;

    fn item(form_id: u32) -> SavedItem {
        SavedItem {
            item: FormId::from_raw(form_id),
            count: 1,
            instance: None,
            weapon: None,
        }
    }

    fn weapon() -> SavedItem {
        SavedItem {
            item: FormId::from_raw(9),
            count: 1,
            instance: Some(9),
            weapon: Some(WeaponState {
                condition: 0.8,
                ammo: Some(FormId::from_raw(10)),
                magazine: 3,
                capacity: 12,
                mods: [None; 3],
            }),
        }
    }

    fn equipment() -> EquipmentSave {
        EquipmentSave {
            weapon: Some(9),
            apparel: None,
        }
    }

    fn ammo() -> PlayerAmmo {
        PlayerAmmo {
            instance: Some(9),
            weapon: Some(FormId::from_raw(8)),
            ammo: Some(FormId::from_raw(11)),
            magazine: 3,
            capacity: 12,
        }
    }

    fn aid() -> Vec<ActiveAidEffect> {
        vec![ActiveAidEffect {
            rate: 2.0,
            remaining: 5.0,
        }]
    }

    fn containers() -> Vec<ContainerSave> {
        vec![ContainerSave {
            reference: FormId::from_raw(11),
            items: vec![item(12)],
            looted: false,
        }]
    }

    fn detached() -> Vec<DetachedContainerSave> {
        vec![DetachedContainerSave {
            reference: FormId::from_raw(13),
            items: Vec::new(),
            looted: true,
            detached_at: 12.5,
            never_reset: true,
        }]
    }

    fn clock() -> ClockSave {
        ClockSave {
            total_hours: 12.5,
            hour: 9.5,
            timescale: 30.0,
            label: Some("NVWastelandClear".to_string()),
            climate: None,
        }
    }

    fn map() -> MapSnapshot {
        MapSnapshot {
            seen: BTreeMap::from([(
                CellCoord::new(-18, 0),
                SeenSnapshot {
                    bits: [1, 2, 3, 4, 5, 6, 7, 8],
                    count: 12,
                    fully_seen: false,
                },
            )]),
            markers: BTreeMap::from([(FormId::from_raw(14), "Goodsprings".to_string())]),
        }
    }

    fn actors() -> Vec<ActorSnapshot> {
        vec![ActorSnapshot {
            reference: FormId::from_raw(16),
            position: Vec3::new(4.0, 5.0, 6.0),
            yaw: 0.75,
            health: 12.0,
            max_health: 20.0,
            dead: false,
        }]
    }

    fn state() -> SaveState {
        SaveState {
            position: Vec3::new(1.0, 2.0, 3.0),
            yaw: 0.5,
            pitch: -0.25,
            health: HealthSave {
                current: 75.0,
                max: 100.0,
            },
            inventory: vec![item(7), weapon()],
            equipment: equipment(),
            ammo: ammo(),
            aid: aid(),
            containers: containers(),
            detached: detached(),
            clock: clock(),
            map: map(),
            actors: actors(),
            picked_up: vec![FormId::from_raw(17)],
            worldspace: "WastelandNV".to_string(),
            cell: "Goodsprings".to_string(),
            interior: false,
        }
    }

    #[test]
    fn loop_state_round_trips() {
        let encoded = encode(&state()).expect("encode");
        let decoded = decode(&encoded).expect("decode");

        assert_eq!(decoded, state());
    }

    #[derive(serde::Serialize)]
    struct OldPayload {
        value: u32,
    }

    #[derive(Debug, serde::Deserialize, PartialEq)]
    struct NewPayload {
        value: u32,

        #[serde(default)]
        added: u32,
    }

    #[test]
    fn additive_fields_load_with_defaults() {
        let old = rmp_serde::to_vec_named(&OldPayload { value: 7 }).expect("encode old");
        let new: NewPayload = rmp_serde::from_slice(&old).expect("decode new");

        assert_eq!(new, NewPayload { value: 7, added: 0 });
    }

    #[test]
    fn a_foreign_file_is_rejected() {
        assert!(decode(b"NOTASAVE").is_err());
    }

    #[test]
    fn a_truncated_file_is_rejected() {
        let encoded = encode(&state()).expect("encode");
        let truncated = &encoded[..encoded.len() - 5];

        assert!(decode(truncated).is_err());
    }
}
