//! The quicksave reader.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use bevy::prelude::Vec3;
use openfnv_formats::FormId;
use openfnv_game::{
    ActiveAidEffect, ActorSnapshot, CellCoord, DetachedContainer, InventoryItem, MapSnapshot,
    PlayerAmmo, SeenSnapshot,
};

use super::super::state::{ClockSave, EquipmentSave, HealthSave, SaveState};
use super::{MAGIC, MAX_ENTRIES, MAX_STRING, VERSION, kind_from_byte, validate};

/// Decodes the save state.
pub(crate) fn decode(bytes: &[u8]) -> Result<SaveState> {
    let mut cursor = Cursor::new(bytes);

    if cursor.take(MAGIC.len())? != MAGIC {
        bail!("not an OpenFNV save");
    }

    let version = cursor.u32()?;

    if version != VERSION {
        bail!("unsupported save version {version}");
    }

    let (position, yaw, pitch, health) = read_player(&mut cursor)?;
    let inventory = read_inventory(&mut cursor)?;
    let equipment = EquipmentSave {
        weapon: cursor.option_form_id()?,
        apparel: cursor.option_form_id()?,
    };
    let ammo = read_ammo(&mut cursor)?;
    let aid = read_aid(&mut cursor)?;
    let containers = read_containers(&mut cursor)?;
    let detached = read_detached(&mut cursor)?;
    let clock = read_clock(&mut cursor)?;
    let map = read_map(&mut cursor)?;
    let actors = read_actors(&mut cursor)?;
    let picked_up = read_picked_up(&mut cursor)?;
    let worldspace = cursor.string()?;
    let cell = cursor.string()?;
    let interior = cursor.u8()? != 0;

    validate(&position, yaw, pitch, &health, &aid, &clock, &actors)?;

    Ok(SaveState {
        position,
        yaw,
        pitch,
        health,
        inventory,
        equipment,
        ammo,
        aid,
        containers,
        detached,
        clock,
        map,
        actors,
        picked_up,
        worldspace,
        cell,
        interior,
    })
}

/// Reads the player transform and health.
fn read_player(cursor: &mut Cursor<'_>) -> Result<(Vec3, f32, f32, HealthSave)> {
    let position = Vec3::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
    let yaw = cursor.f32()?;
    let pitch = cursor.f32()?;
    let health = HealthSave {
        current: cursor.f32()?,
        max: cursor.f32()?,
    };

    Ok((position, yaw, pitch, health))
}

/// Reads inventory stacks.
fn read_inventory(cursor: &mut Cursor<'_>) -> Result<Vec<InventoryItem>> {
    let count = cursor.count()?;
    let mut items = Vec::with_capacity(count);

    for _ in 0..count {
        items.push(InventoryItem {
            item: FormId::from_raw(cursor.u32()?),
            label: cursor.string()?,
            count: cursor.i32()?,
            kind: kind_from_byte(cursor.u8()?)?,
            weight: cursor.f32()?,
        });
    }

    Ok(items)
}

/// Reads the equipped weapon's magazine and loaded ammo type.
fn read_ammo(cursor: &mut Cursor<'_>) -> Result<PlayerAmmo> {
    let ammo = PlayerAmmo {
        weapon: cursor.option_form_id()?,
        ammo: cursor.option_form_id()?,
        magazine: cursor.u32()?,
        capacity: cursor.u32()?,
    };

    if ammo.magazine > ammo.capacity {
        bail!("save contains invalid ammo");
    }

    Ok(ammo)
}

/// Reads active timed aid effects.
fn read_aid(cursor: &mut Cursor<'_>) -> Result<Vec<ActiveAidEffect>> {
    let count = cursor.count()?;
    let mut effects = Vec::with_capacity(count);

    for _ in 0..count {
        effects.push(ActiveAidEffect {
            rate: cursor.f32()?,
            remaining: cursor.f32()?,
        });
    }

    Ok(effects)
}

/// Reads the fields shared by live and detached containers.
fn read_container_base(cursor: &mut Cursor<'_>) -> Result<(FormId, Vec<InventoryItem>, bool)> {
    let reference = FormId::from_raw(cursor.u32()?);
    let items = read_inventory(cursor)?;
    let looted = cursor.u8()? != 0;

    Ok((reference, items, looted))
}

/// Reads live containers.
fn read_containers(cursor: &mut Cursor<'_>) -> Result<Vec<super::super::state::ContainerSave>> {
    let count = cursor.count()?;
    let mut containers = Vec::with_capacity(count);

    for _ in 0..count {
        let (reference, items, looted) = read_container_base(cursor)?;
        containers.push(super::super::state::ContainerSave {
            reference,
            label: cursor.string()?,
            items,
            looted,
        });
    }

    Ok(containers)
}

/// Reads containers saved at cell detach.
fn read_detached(cursor: &mut Cursor<'_>) -> Result<Vec<DetachedContainer>> {
    let count = cursor.count()?;
    let mut containers = Vec::with_capacity(count);

    for _ in 0..count {
        let detached_at = cursor.f64()?;
        let never_reset = cursor.u8()? != 0;
        let (reference, items, looted) = read_container_base(cursor)?;
        containers.push(DetachedContainer {
            reference,
            items,
            looted,
            detached_at,
            never_reset,
        });
    }

    Ok(containers)
}

/// Reads clock and weather identity.
fn read_clock(cursor: &mut Cursor<'_>) -> Result<ClockSave> {
    Ok(ClockSave {
        total_hours: cursor.f64()?,
        hour: cursor.f32()?,
        timescale: cursor.f32()?,
        label: cursor.option_string()?,
        climate: cursor.option_string()?,
    })
}

/// Reads seen grids and markers.
fn read_map(cursor: &mut Cursor<'_>) -> Result<MapSnapshot> {
    let seen_count = cursor.count()?;
    let mut seen = BTreeMap::new();

    for _ in 0..seen_count {
        let coord = CellCoord::new(cursor.i32()?, cursor.i32()?);
        let mut bits = [0u32; 8];

        for word in &mut bits {
            *word = cursor.u32()?;
        }

        seen.insert(
            coord,
            SeenSnapshot {
                bits,
                count: cursor.u16()?,
                fully_seen: cursor.u8()? != 0,
            },
        );
    }

    let marker_count = cursor.count()?;
    let mut markers = BTreeMap::new();

    for _ in 0..marker_count {
        markers.insert(FormId::from_raw(cursor.u32()?), cursor.string()?);
    }

    Ok(MapSnapshot { seen, markers })
}

/// Reads taken world-item references.
fn read_picked_up(cursor: &mut Cursor<'_>) -> Result<Vec<FormId>> {
    let count = cursor.count()?;
    let mut references = Vec::with_capacity(count);

    for _ in 0..count {
        references.push(FormId::from_raw(cursor.u32()?));
    }

    Ok(references)
}

/// Reads placed actor states.
fn read_actors(cursor: &mut Cursor<'_>) -> Result<Vec<ActorSnapshot>> {
    let count = cursor.count()?;
    let mut actors = Vec::with_capacity(count);

    for _ in 0..count {
        actors.push(ActorSnapshot {
            reference: FormId::from_raw(cursor.u32()?),
            position: Vec3::new(cursor.f32()?, cursor.f32()?, cursor.f32()?),
            yaw: cursor.f32()?,
            health: cursor.f32()?,
            max_health: cursor.f32()?,
            dead: cursor.u8()? != 0,
        });
    }

    Ok(actors)
}

/// A bounds-checked save reader.
struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .context("save offset overflow")?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .context("save is truncated")?;
        self.offset = end;

        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;
        let array: [u8; 2] = bytes.try_into().context("save integer is truncated")?;

        Ok(u16::from_le_bytes(array))
    }

    fn u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;
        let array: [u8; 4] = bytes.try_into().context("save integer is truncated")?;

        Ok(u32::from_le_bytes(array))
    }

    fn i32(&mut self) -> Result<i32> {
        let bytes = self.take(4)?;
        let array: [u8; 4] = bytes.try_into().context("save integer is truncated")?;

        Ok(i32::from_le_bytes(array))
    }

    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn f64(&mut self) -> Result<f64> {
        let bytes = self.take(8)?;
        let array: [u8; 8] = bytes.try_into().context("save float is truncated")?;

        Ok(f64::from_le_bytes(array))
    }

    fn count(&mut self) -> Result<usize> {
        let count = usize::try_from(self.u32()?).context("save count is too large")?;

        if count > MAX_ENTRIES {
            bail!("save list is too long");
        }

        Ok(count)
    }

    fn string(&mut self) -> Result<String> {
        let len = usize::from(self.u16()?);

        if len > MAX_STRING {
            bail!("save string is too long");
        }

        String::from_utf8(self.take(len)?.to_vec()).context("save string is not UTF-8")
    }

    fn option_string(&mut self) -> Result<Option<String>> {
        if self.u8()? != 0 {
            Ok(Some(self.string()?))
        } else {
            Ok(None)
        }
    }

    fn option_form_id(&mut self) -> Result<Option<FormId>> {
        if self.u8()? != 0 {
            Ok(Some(FormId::from_raw(self.u32()?)))
        } else {
            Ok(None)
        }
    }
}
