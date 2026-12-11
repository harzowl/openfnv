//! The quicksave writer.

use anyhow::{Context, Result, bail};
use openfnv_formats::FormId;
use openfnv_game::{ActorSnapshot, DetachedContainer, InventoryItem, MapSnapshot};

use super::super::state::{ClockSave, ContainerSave, SaveState};
use super::{MAGIC, MAX_ENTRIES, MAX_STRING, VERSION, kind_byte};

/// Encodes the save state.
pub(crate) fn encode(state: &SaveState) -> Result<Vec<u8>> {
    let mut writer = Writer::default();

    writer.bytes.extend_from_slice(MAGIC);
    writer.u32(VERSION);
    write_player(&mut writer, state);
    write_inventory(&mut writer, &state.inventory)?;
    writer.option_form_id(state.equipment.weapon);
    writer.option_form_id(state.equipment.apparel);
    write_ammo(&mut writer, &state.ammo);
    write_aid(&mut writer, &state.aid)?;
    write_containers(&mut writer, &state.containers)?;
    write_detached(&mut writer, &state.detached)?;
    write_clock(&mut writer, &state.clock)?;
    write_map(&mut writer, &state.map)?;
    write_actors(&mut writer, &state.actors)?;
    write_picked_up(&mut writer, &state.picked_up)?;
    writer.string(&state.worldspace)?;
    writer.string(&state.cell)?;
    writer.u8(u8::from(state.interior));

    Ok(writer.bytes)
}

/// Writes the player transform and health.
fn write_player(writer: &mut Writer, state: &SaveState) {
    for value in [
        state.position.x,
        state.position.y,
        state.position.z,
        state.yaw,
        state.pitch,
        state.health.current,
        state.health.max,
    ] {
        writer.f32(value);
    }
}

/// Writes inventory stacks.
fn write_inventory(writer: &mut Writer, items: &[InventoryItem]) -> Result<()> {
    writer.count(items.len())?;

    for item in items {
        writer.u32(item.item.raw());
        writer.string(&item.label)?;
        writer.i32(item.count);
        writer.u8(kind_byte(item.kind));
        writer.f32(item.weight);
    }

    Ok(())
}

/// Writes the equipped weapon's magazine and loaded ammo type.
fn write_ammo(writer: &mut Writer, ammo: &openfnv_game::PlayerAmmo) {
    writer.option_form_id(ammo.weapon);
    writer.option_form_id(ammo.ammo);
    writer.u32(ammo.magazine);
    writer.u32(ammo.capacity);
}

/// Writes active timed aid effects.
fn write_aid(writer: &mut Writer, effects: &[openfnv_game::ActiveAidEffect]) -> Result<()> {
    writer.count(effects.len())?;

    for effect in effects {
        writer.f32(effect.rate);
        writer.f32(effect.remaining);
    }

    Ok(())
}

/// Writes the fields shared by live and detached containers.
fn write_container_base(
    writer: &mut Writer,
    reference: FormId,
    items: &[InventoryItem],
    looted: bool,
) -> Result<()> {
    writer.u32(reference.raw());
    write_inventory(writer, items)?;
    writer.u8(u8::from(looted));

    Ok(())
}

/// Writes live containers.
fn write_containers(writer: &mut Writer, containers: &[ContainerSave]) -> Result<()> {
    writer.count(containers.len())?;

    for container in containers {
        write_container_base(
            writer,
            container.reference,
            &container.items,
            container.looted,
        )?;
        writer.string(&container.label)?;
    }

    Ok(())
}

/// Writes containers saved at cell detach.
fn write_detached(writer: &mut Writer, containers: &[DetachedContainer]) -> Result<()> {
    writer.count(containers.len())?;

    for container in containers {
        writer.f64(container.detached_at);
        writer.u8(u8::from(container.never_reset));
        write_container_base(
            writer,
            container.reference,
            &container.items,
            container.looted,
        )?;
    }

    Ok(())
}

/// Writes clock and weather identity.
fn write_clock(writer: &mut Writer, clock: &ClockSave) -> Result<()> {
    writer.f64(clock.total_hours);
    writer.f32(clock.hour);
    writer.f32(clock.timescale);
    writer.option_string(clock.label.as_ref())?;
    writer.option_string(clock.climate.as_ref())?;

    Ok(())
}

/// Writes seen grids and markers.
fn write_map(writer: &mut Writer, map: &MapSnapshot) -> Result<()> {
    writer.count(map.seen.len())?;

    for (coord, cell) in &map.seen {
        writer.i32(coord.x);
        writer.i32(coord.y);

        for word in cell.bits {
            writer.u32(word);
        }

        writer.u16(cell.count);
        writer.u8(u8::from(cell.fully_seen));
    }

    writer.count(map.markers.len())?;

    for (form_id, label) in &map.markers {
        writer.u32(form_id.raw());
        writer.string(label)?;
    }

    Ok(())
}

/// Writes taken world-item references.
fn write_picked_up(writer: &mut Writer, references: &[FormId]) -> Result<()> {
    writer.count(references.len())?;

    for reference in references {
        writer.u32(reference.raw());
    }

    Ok(())
}

/// Writes placed actor states.
fn write_actors(writer: &mut Writer, actors: &[ActorSnapshot]) -> Result<()> {
    writer.count(actors.len())?;

    for actor in actors {
        writer.u32(actor.reference.raw());
        writer.f32(actor.position.x);
        writer.f32(actor.position.y);
        writer.f32(actor.position.z);
        writer.f32(actor.yaw);
        writer.f32(actor.health);
        writer.f32(actor.max_health);
        writer.u8(u8::from(actor.dead));
    }

    Ok(())
}

/// A little-endian save writer.
#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    fn u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn i32(&mut self, value: i32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    fn f64(&mut self, value: f64) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn count(&mut self, value: usize) -> Result<()> {
        if value > MAX_ENTRIES {
            bail!("save list is too long");
        }

        self.u32(u32::try_from(value).context("save list is too long")?);

        Ok(())
    }

    fn string(&mut self, value: &str) -> Result<()> {
        if value.len() > MAX_STRING {
            bail!("save string is too long");
        }

        self.u16(u16::try_from(value.len()).context("save string is too long")?);
        self.bytes.extend_from_slice(value.as_bytes());

        Ok(())
    }

    fn option_string(&mut self, value: Option<&String>) -> Result<()> {
        match value {
            Some(value) => {
                self.u8(1);
                self.string(value)
            }
            None => {
                self.u8(0);

                Ok(())
            }
        }
    }

    fn option_form_id(&mut self, value: Option<FormId>) {
        match value {
            Some(form_id) => {
                self.u8(1);
                self.u32(form_id.raw());
            }
            None => self.u8(0),
        }
    }
}
