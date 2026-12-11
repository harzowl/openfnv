//! Binary codec for the own-format quicksave.

mod reader;
mod writer;

use anyhow::{Result, bail};
use bevy::prelude::Vec3;
use openfnv_game::{ActiveAidEffect, ActorSnapshot, InventoryKind};

pub(crate) use reader::decode;
pub(crate) use writer::encode;

use super::state::{ClockSave, HealthSave};

/// Save file magic.
const MAGIC: &[u8; 8] = b"OPENFNV1";

/// Save schema version.
///
/// 8: per-weapon magazines and active timed aid effects are stored.
const VERSION: u32 = 8;

/// Maximum UTF-8 byte length of one saved string.
const MAX_STRING: usize = 4096;

/// Maximum number of entries in one saved list.
const MAX_ENTRIES: usize = 100_000;

/// Maps an inventory kind to its save byte.
fn kind_byte(kind: InventoryKind) -> u8 {
    match kind {
        InventoryKind::Weapon => 0,
        InventoryKind::Apparel => 1,
        InventoryKind::Aid => 2,
        InventoryKind::Other => 3,
    }
}

/// Reads an inventory kind from its save byte.
fn kind_from_byte(value: u8) -> Result<InventoryKind> {
    Ok(match value {
        0 => InventoryKind::Weapon,
        1 => InventoryKind::Apparel,
        2 => InventoryKind::Aid,
        3 => InventoryKind::Other,
        _ => bail!("unknown inventory kind {value}"),
    })
}

/// Rejects non-finite or impossible player and clock values.
fn validate(
    position: &Vec3,
    yaw: f32,
    pitch: f32,
    health: &HealthSave,
    aid: &[ActiveAidEffect],
    clock: &ClockSave,
    actors: &[ActorSnapshot],
) -> Result<()> {
    if !position.is_finite() || !yaw.is_finite() || !pitch.is_finite() {
        bail!("save contains a non-finite transform");
    }

    if !health.current.is_finite() || !health.max.is_finite() || health.max <= 0.0 {
        bail!("save contains invalid health");
    }

    for effect in aid {
        if !effect.rate.is_finite() || !effect.remaining.is_finite() {
            bail!("save contains a non-finite aid effect");
        }

        if effect.rate < 0.0 || effect.remaining < 0.0 {
            bail!("save contains an invalid aid effect");
        }
    }

    if !clock.total_hours.is_finite() || !clock.hour.is_finite() || !clock.timescale.is_finite() {
        bail!("save contains an invalid clock");
    }

    for actor in actors {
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use openfnv_formats::FormId;
    use openfnv_game::{CellCoord, DetachedContainer, MapSnapshot, PlayerAmmo, SeenSnapshot};

    use super::super::state::*;
    use super::super::test_support::item;
    use super::*;

    fn aid() -> Vec<ActiveAidEffect> {
        vec![ActiveAidEffect {
            rate: 2.0,
            remaining: 5.0,
        }]
    }

    fn containers() -> Vec<ContainerSave> {
        vec![ContainerSave {
            reference: FormId::from_raw(11),
            label: "Dumpster".to_string(),
            items: vec![item(12, "Cap")],
            looted: false,
        }]
    }

    fn detached() -> Vec<DetachedContainer> {
        vec![DetachedContainer {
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
            inventory: vec![item(7, "Stimpak")],
            equipment: EquipmentSave {
                weapon: Some(FormId::from_raw(9)),
                apparel: None,
            },
            ammo: PlayerAmmo {
                weapon: Some(FormId::from_raw(9)),
                ammo: Some(FormId::from_raw(10)),
                magazine: 7,
                capacity: 12,
            },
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

    #[test]
    fn a_foreign_file_is_rejected() {
        assert!(decode(b"NOTASAVE").is_err());
    }

    #[test]
    fn a_truncated_file_is_rejected() {
        let encoded = encode(&state()).expect("encode");

        assert!(decode(&encoded[..encoded.len() - 1]).is_err());
    }
}
