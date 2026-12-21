//! Inventory item, equipment and container records.

use std::ops::{Deref, DerefMut};

use super::ItemKind;
use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, i32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::records::item_extra::ItemExtra;
use crate::signature::{BIPL, BMDT, CNTO, COED, DAT2, DATA, DNAM, EDID, ENIT, ETYP, FULL, SCRI};

/// Stack count and secondary `COED` word carried by a container entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContainerEntryValues {
    /// Stack count from `CNTO`.
    pub count: i32,

    /// Raw second `COED` word, either a global form or required faction rank.
    pub extra: u32,
}

/// One item stack stored in a container's base record.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerEntry {
    /// Item base form from `CNTO`.
    pub item: FormId,

    /// Stack count and secondary word from `CNTO` and `COED`.
    pub values: ContainerEntryValues,

    /// Owner form from `COED`, or `None` when absent.
    pub owner: Option<FormId>,

    /// Item condition fraction from `COED`, when present.
    pub condition: Option<f32>,
}

impl Deref for ContainerEntry {
    type Target = ContainerEntryValues;

    fn deref(&self) -> &Self::Target {
        &self.values
    }
}

impl DerefMut for ContainerEntry {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.values
    }
}

/// Value, weight, health, armor and equipment flags shared by item families.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemStats {
    /// Base item value from `DATA` or `ENIT`.
    pub value: i32,

    /// Base weight in game units.
    pub weight: f32,

    /// Base item maximum health from `DATA`, zero when the family has none.
    pub health: i32,

    /// Damage resistance from armor `DNAM`.
    pub armor_rating: f32,

    /// Damage threshold from armor `DNAM`.
    pub armor_dt: f32,

    /// Biped slot bit mask from armor `BMDT`.
    pub biped_slots: u32,

    /// Whether armor `BMDT` marks the item as heavy.
    pub heavy_armor: bool,

    /// Whether armor `BMDT` marks the item as power armor.
    pub power_armor: bool,

    /// Whether the record marks the item as non-playable.
    pub non_playable: bool,

    /// Whether a container respawns its contents.
    pub respawns: bool,
}

/// Fields decoded from one item or container record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Item {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Record family and engine form type.
    pub kind: ItemKind,

    /// Value, weight, health, armor and equipment flags.
    pub stats: ItemStats,

    /// Equipment type from `ETYP`.
    pub equip_type: Option<i32>,

    /// Optional `BIPL` form-list link used for supplemental biped models.
    pub biped_model_list: Option<FormId>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<FormId>,

    /// Base items stored in a container record.
    pub contained_items: Vec<ContainerEntry>,
}

impl Deref for Item {
    type Target = ItemStats;

    fn deref(&self) -> &Self::Target {
        &self.stats
    }
}

impl DerefMut for Item {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.stats
    }
}

#[bon::bon]
impl Item {
    /// Decodes one item or container subrecord stream for its record family.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn decode<'a>(
        kind: ItemKind,
        fields: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        let mut item = Self {
            kind,
            ..Self::default()
        };

        for crate::RecordField { signature, data } in fields {
            item.apply(signature, data)?;
        }

        Ok(item)
    }

    /// Applies one subrecord to this item.
    fn apply(&mut self, subrecord: Signature, data: &[u8]) -> Result<()> {
        match subrecord {
            EDID => self.editor_id = Some(text(subrecord, data)?),
            FULL => self.name = Some(text(subrecord, data)?),
            DATA => self.decode_data(data)?,
            DNAM => self.decode_dnam(data)?,
            BMDT => self.decode_biped(data)?,
            ETYP => self.equip_type = Some(i32_value(subrecord, data)?),
            BIPL => {
                self.biped_model_list = Some(FormId::from_raw(uni32_value(subrecord, data)?));
            }
            SCRI => self.script = Some(FormId::from_raw(uni32_value(subrecord, data)?)),
            ENIT => self.decode_enit_value(data)?,
            DAT2 => self.decode_ammo_extra(data)?,
            CNTO => self.decode_container_item(subrecord, data)?,
            COED => self.decode_container_extra(subrecord, data)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes the record-family-specific `DATA` data.
    fn decode_data(&mut self, data: &[u8]) -> Result<()> {
        match self.kind {
            ItemKind::Armor | ItemKind::Weapon => self.decode_slot_data(data, Some(4), 8),
            ItemKind::Miscellaneous | ItemKind::Key | ItemKind::WeaponMod => {
                self.decode_slot_data(data, None, 4)
            }
            ItemKind::Book => self.decode_book_data(data),
            ItemKind::Ammo => self.decode_ammo_data(data),
            ItemKind::Ingredient | ItemKind::Ingestible => {
                self.weight = f32_value(DATA, data)?;

                Ok(())
            }
            ItemKind::Container => self.decode_container_data(data),
            ItemKind::CaravanMoney | ItemKind::CaravanCard => {
                self.value = uni32_value(DATA, data)? as i32;

                Ok(())
            }
            ItemKind::Light => self.decode_light_data(data),
            ItemKind::Note => {
                if data.is_empty() {
                    return Err(DataError::wrong_size(DATA, 0, 1));
                }

                Ok(())
            }
            ItemKind::Chip => Ok(()),
        }
    }

    /// Decodes value, optional health and weight from a fixed item `DATA` data.
    fn decode_slot_data(
        &mut self,
        data: &[u8],
        health: Option<usize>,
        weight: usize,
    ) -> Result<()> {
        if data.len() < 4 {
            return Err(DataError::wrong_size(DATA, data.len(), 4));
        }

        self.value = i32_value(DATA, data.get(..4).unwrap_or_default())?;

        if let Some(offset) = health {
            self.health = i32_value(
                DATA,
                data.get(offset..offset + 4).ok_or(DataError::wrong_size(
                    DATA,
                    data.len(),
                    offset + 4,
                ))?,
            )?;
        }

        let bytes = data.get(weight..weight + 4).ok_or(DataError::wrong_size(
            DATA,
            data.len(),
            weight + 4,
        ))?;
        self.weight = f32_value(DATA, bytes)?;

        Ok(())
    }

    /// Reads book value and weight after the flags and skill bytes.
    fn decode_book_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 10 {
            return Err(DataError::wrong_size(DATA, data.len(), 10));
        }

        self.value = i32_value(DATA, data.get(2..6).unwrap_or_default())?;

        self.weight = f32_value(DATA, data.get(6..10).unwrap_or_default())?;

        Ok(())
    }

    /// Reads the ammo value from the `DATA` payload, requiring at least 12 bytes
    /// and decoding the four-byte integer at offset 8.
    fn decode_ammo_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::wrong_size(DATA, data.len(), 12));
        }

        self.value = i32_value(DATA, data.get(8..12).unwrap_or_default())?;

        Ok(())
    }

    /// Reads the leading value from an inventory `ENIT` data.
    fn decode_enit_value(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 4 {
            return Err(DataError::wrong_size(ENIT, data.len(), 4));
        }

        self.value = i32_value(ENIT, data.get(..4).unwrap_or_default())?;

        Ok(())
    }

    /// Reads container flags and weight from its `DATA` data.
    fn decode_container_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 5 {
            return Err(DataError::wrong_size(DATA, data.len(), 5));
        }

        self.respawns = data[0] & 0x02 != 0;

        let weight = if data.len() >= 8 { 4 } else { 1 };
        self.weight = f32_value(DATA, data.get(weight..weight + 4).unwrap_or_default())?;

        Ok(())
    }

    /// Reads light value and weight from its `DATA` data.
    fn decode_light_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 32 {
            return Err(DataError::wrong_size(DATA, data.len(), 32));
        }

        self.value = i32_value(DATA, data.get(24..28).unwrap_or_default())?;

        self.weight = f32_value(DATA, data.get(28..32).unwrap_or_default())?;

        Ok(())
    }

    /// Decodes armor rating and damage threshold, or weapon flags, from `DNAM`.
    fn decode_dnam(&mut self, data: &[u8]) -> Result<()> {
        match self.kind {
            ItemKind::Armor => {
                if data.len() < 4 || (data.len() > 4 && data.len() < 8) {
                    return Err(DataError::wrong_size(
                        DNAM,
                        data.len(),
                        if data.len() < 4 { 4 } else { 8 },
                    ));
                }

                let rating = i16::from_le_bytes([data[0], data[1]]);

                self.armor_rating = f32::from(rating) / 100.0;

                if data.len() >= 8 {
                    self.armor_dt = f32_value(DNAM, data.get(4..8).unwrap_or_default())?;
                }
            }
            ItemKind::Weapon if data.len() >= 13 => {
                self.non_playable = data[12] & 0x80 != 0;
            }
            _ => {}
        }

        Ok(())
    }

    /// Decodes biped slots and armor class flags from `BMDT`.
    fn decode_biped(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 5 {
            return Err(DataError::wrong_size(BMDT, data.len(), 5));
        }

        self.biped_slots = uni32_value(BMDT, data.get(..4).unwrap_or_default())?;

        let flags = data[4];
        self.heavy_armor = flags & 0x80 != 0;
        self.power_armor = flags & 0x20 != 0;
        self.non_playable |= flags & 0x40 != 0;

        Ok(())
    }

    /// Decodes ammunition weight from `DAT2`.
    fn decode_ammo_extra(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::wrong_size(DAT2, data.len(), 12));
        }

        self.weight = f32_value(DAT2, data.get(8..12).unwrap_or_default())?;

        Ok(())
    }

    /// Appends one `CNTO` container item entry.
    fn decode_container_item(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        if data.len() < 8 {
            return Err(DataError::wrong_size(signature, data.len(), 8));
        }

        let item = FormId::from_raw(uni32_value(signature, data.get(..4).unwrap_or_default())?);

        let count = i32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        self.contained_items.push(ContainerEntry {
            item,
            values: ContainerEntryValues { count, extra: 0 },
            owner: None,
            condition: None,
        });

        Ok(())
    }

    /// Attaches `COED` extra data to the latest container item entry.
    fn decode_container_extra(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        let decoded = ItemExtra::decode(signature, data)?;

        if let Some(entry) = self.contained_items.last_mut() {
            decoded.apply(
                &mut entry.owner,
                &mut entry.values.extra,
                &mut entry.condition,
            );
        }

        Ok(())
    }
}
