//! Inventory item, equipment and container records.

use super::ItemKind;
use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, i32_value, text, u32_value};
use crate::error::{DataError, Result};
use crate::records::item_extra::decode as decode_extra;
use crate::signature::{
    BIPL, BMDT, CNTO, COED, DAT2, DATA, DNAM, EDID, ENIT, ETYP, FULL, MOD3, MODL, SCRI,
};

/// One item stack stored in a container's base record.
#[derive(Debug, Clone, PartialEq)]
pub struct ContainerEntry {
    /// Item base form from `CNTO`.
    pub item: FormId,

    /// Stack count from `CNTO`.
    pub count: i32,

    /// Owner form from `COED`, or `None` when absent.
    pub owner: Option<FormId>,

    /// Raw second `COED` word, either a global form or required faction rank.
    pub extra: u32,

    /// Item condition fraction from `COED`, when present.
    pub condition: Option<f32>,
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

    /// Equipment type from `ETYP`.
    pub equip_type: Option<i32>,

    /// Optional `BIPL` form-list link used for supplemental biped models.
    pub biped_model_list: Option<FormId>,

    /// Male armor biped model path from `MODL`, or first general model path.
    pub biped_model: Option<String>,

    /// Female armor biped model path from `MOD3`, when present.
    pub female_biped_model: Option<String>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<FormId>,

    /// Whether a container respawns its contents.
    pub respawns: bool,

    /// Base items stored in a container record.
    pub contained_items: Vec<ContainerEntry>,
}

impl Item {
    /// Returns the general model path from `MODL`, or the male biped model for armor.
    #[must_use]
    pub fn model(&self) -> Option<&str> {
        self.biped_model.as_deref()
    }

    /// Decodes one item or container subrecord stream for its record family.
    pub fn decode<'a>(
        kind: ItemKind,
        fields: impl IntoIterator<Item = (Signature, &'a [u8])>,
    ) -> Result<Self> {
        let mut item = Self {
            kind,
            ..Self::default()
        };

        for (signature, data) in fields {
            item.apply(signature, data)?;
        }

        Ok(item)
    }

    /// Applies one subrecord to this item.
    fn apply(&mut self, subrecord: Signature, payload: &[u8]) -> Result<()> {
        match subrecord {
            EDID => self.editor_id = Some(text(subrecord, payload)?),
            FULL => self.name = Some(text(subrecord, payload)?),
            DATA => self.decode_data(payload)?,
            DNAM => self.decode_dnam(payload)?,
            BMDT => self.decode_biped(payload)?,
            ETYP => self.equip_type = Some(i32_value(subrecord, payload)?),
            BIPL => {
                self.biped_model_list = Some(FormId::from_raw(u32_value(subrecord, payload)?));
            }
            MODL => self.biped_model = Some(text(subrecord, payload)?),
            MOD3 => self.female_biped_model = Some(text(subrecord, payload)?),
            SCRI => self.script = Some(FormId::from_raw(u32_value(subrecord, payload)?)),
            ENIT => self.decode_enit_value(payload)?,
            DAT2 => self.decode_ammo_extra(payload)?,
            CNTO => self.decode_container_item(subrecord, payload)?,
            COED => self.decode_container_extra(subrecord, payload)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes the record-family-specific `DATA` payload.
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
                self.value = u32_value(DATA, data)? as i32;

                Ok(())
            }
            ItemKind::Light => self.decode_light_data(data),
            ItemKind::Note => {
                if data.is_empty() {
                    return Err(DataError::WrongSize {
                        signature: DATA,
                        size: 0,
                        expected: 1,
                    });
                }

                Ok(())
            }
            ItemKind::Chip => Ok(()),
        }
    }

    /// Decodes value, optional health and weight from a fixed item `DATA` payload.
    fn decode_slot_data(
        &mut self,
        data: &[u8],
        health: Option<usize>,
        weight: usize,
    ) -> Result<()> {
        if data.len() < 4 {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: 4,
            });
        }

        self.value = i32_value(DATA, data.get(..4).unwrap_or_default())?;

        if let Some(offset) = health {
            self.health = i32_value(
                DATA,
                data.get(offset..offset + 4).ok_or(DataError::WrongSize {
                    signature: DATA,
                    size: data.len(),
                    expected: offset + 4,
                })?,
            )?;
        }

        let bytes = data.get(weight..weight + 4).ok_or(DataError::WrongSize {
            signature: DATA,
            size: data.len(),
            expected: weight + 4,
        })?;
        self.weight = f32_value(DATA, bytes)?;

        Ok(())
    }

    /// Reads book value and weight after the flags and skill bytes.
    fn decode_book_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 10 {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: 10,
            });
        }

        self.value = i32_value(DATA, data.get(2..6).unwrap_or_default())?;

        self.weight = f32_value(DATA, data.get(6..10).unwrap_or_default())?;

        Ok(())
    }

    /// Reads ammo value from its `DATA` payload.
    fn decode_ammo_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: 12,
            });
        }

        self.value = i32_value(DATA, data.get(8..12).unwrap_or_default())?;

        Ok(())
    }

    /// Reads the leading value from an inventory `ENIT` payload.
    fn decode_enit_value(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 4 {
            return Err(DataError::WrongSize {
                signature: ENIT,
                size: data.len(),
                expected: 4,
            });
        }

        self.value = i32_value(ENIT, data.get(..4).unwrap_or_default())?;

        Ok(())
    }

    /// Reads container flags and weight from its `DATA` payload.
    fn decode_container_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 5 {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: 5,
            });
        }

        self.respawns = data[0] & 0x02 != 0;

        let weight = if data.len() >= 8 { 4 } else { 1 };
        self.weight = f32_value(DATA, data.get(weight..weight + 4).unwrap_or_default())?;

        Ok(())
    }

    /// Reads light value and weight from its `DATA` payload.
    fn decode_light_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 32 {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: 32,
            });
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
                    return Err(DataError::WrongSize {
                        signature: DNAM,
                        size: data.len(),
                        expected: if data.len() < 4 { 4 } else { 8 },
                    });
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
            return Err(DataError::WrongSize {
                signature: BMDT,
                size: data.len(),
                expected: 5,
            });
        }

        self.biped_slots = u32_value(BMDT, data.get(..4).unwrap_or_default())?;

        let flags = data[4];
        self.heavy_armor = flags & 0x80 != 0;
        self.power_armor = flags & 0x20 != 0;
        self.non_playable |= flags & 0x40 != 0;

        Ok(())
    }

    /// Decodes ammunition weight from `DAT2`.
    fn decode_ammo_extra(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::WrongSize {
                signature: DAT2,
                size: data.len(),
                expected: 12,
            });
        }

        self.weight = f32_value(DAT2, data.get(8..12).unwrap_or_default())?;

        Ok(())
    }

    /// Appends one `CNTO` container item entry.
    fn decode_container_item(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        if data.len() < 8 {
            return Err(DataError::WrongSize {
                signature,
                size: data.len(),
                expected: 8,
            });
        }

        let item = FormId::from_raw(u32_value(signature, data.get(..4).unwrap_or_default())?);

        let count = i32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        self.contained_items.push(ContainerEntry {
            item,
            count,
            owner: None,
            extra: 0,
            condition: None,
        });

        Ok(())
    }

    /// Attaches `COED` extra data to the latest container item entry.
    fn decode_container_extra(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        let (owner, extra, condition) = decode_extra(signature, data)?;

        if let Some(entry) = self.contained_items.last_mut() {
            entry.owner = owner;
            entry.extra = extra;
            entry.condition = Some(condition);
        }

        Ok(())
    }
}
