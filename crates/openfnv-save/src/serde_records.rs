//! Manual serde boundaries for shared runtime records wrapped by save types.

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use std::fmt::{Formatter, Result as FmtResult};

use crate::state::SavedControls;
use crate::state::{SavedInventoryStack, SavedSpecial};

impl Serialize for SavedSpecial {
    fn serialize<W: Serializer>(&self, writer: W) -> Result<W::Ok, W::Error> {
        let mut fields = writer.serialize_struct("SavedSpecial", 7)?;

        fields.serialize_field("strength", &self.attributes.strength)?;
        fields.serialize_field("perception", &self.attributes.perception)?;
        fields.serialize_field("endurance", &self.attributes.endurance)?;
        fields.serialize_field("charisma", &self.attributes.charisma)?;
        fields.serialize_field("intelligence", &self.attributes.intelligence)?;
        fields.serialize_field("agility", &self.attributes.agility)?;
        fields.serialize_field("luck", &self.attributes.luck)?;

        fields.end()
    }
}

impl<'de> Deserialize<'de> for SavedSpecial {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(SavedSpecialVisitor)
    }
}

/// Map visitor decoding one flat SPECIAL attribute record.
struct SavedSpecialVisitor;

impl<'de> Visitor<'de> for SavedSpecialVisitor {
    type Value = SavedSpecial;

    fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("a SPECIAL attribute map")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut attributes = openfnv_data::ActorAttributes::default();

        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "strength" => attributes.strength = map.next_value()?,
                "perception" => attributes.perception = map.next_value()?,
                "endurance" => attributes.endurance = map.next_value()?,
                "charisma" => attributes.charisma = map.next_value()?,
                "intelligence" => attributes.intelligence = map.next_value()?,
                "agility" => attributes.agility = map.next_value()?,
                "luck" => attributes.luck = map.next_value()?,
                _ => {
                    let _: serde::de::IgnoredAny = map.next_value()?;
                }
            }
        }

        Ok(SavedSpecial { attributes })
    }
}

impl Serialize for SavedControls {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut record = serializer.serialize_struct("SavedControls", 7)?;

        record.serialize_field("movement", &self.controls.movement)?;
        record.serialize_field("pipboy", &self.controls.pipboy)?;
        record.serialize_field("fighting", &self.controls.fighting)?;
        record.serialize_field("pov", &self.controls.pov)?;
        record.serialize_field("looking", &self.controls.looking)?;
        record.serialize_field("rollover", &self.controls.rollover)?;
        record.serialize_field("sneaking", &self.controls.sneaking)?;

        record.end()
    }
}

impl<'de> Deserialize<'de> for SavedControls {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(SavedControlsVisitor)
    }
}

/// Map visitor decoding one flat disabled-control record.
struct SavedControlsVisitor;

impl<'de> Visitor<'de> for SavedControlsVisitor {
    type Value = SavedControls;

    fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("a disabled-control map")
    }

    fn visit_map<M>(self, mut entries: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut controls = openfnv_data::DisabledControls::default();

        while let Some(key) = entries.next_key::<String>()? {
            match key.as_str() {
                "movement" => controls.movement = entries.next_value()?,
                "pipboy" => controls.pipboy = entries.next_value()?,
                "fighting" => controls.fighting = entries.next_value()?,
                "pov" => controls.pov = entries.next_value()?,
                "looking" => controls.looking = entries.next_value()?,
                "rollover" => controls.rollover = entries.next_value()?,
                "sneaking" => controls.sneaking = entries.next_value()?,
                _ => {
                    let _: serde::de::IgnoredAny = entries.next_value()?;
                }
            }
        }

        Ok(SavedControls { controls })
    }
}

impl Serialize for SavedInventoryStack {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("SavedInventoryStack", 6)?;

        state.serialize_field("item", &self.core.item.raw())?;
        state.serialize_field("count", &self.core.state.count)?;
        state.serialize_field("condition", &self.core.state.condition)?;
        state.serialize_field("equipped", &self.core.state.equipped)?;
        state.serialize_field("owner", &self.core.owner.map(openfnv_core::FormId::raw))?;
        state.serialize_field(
            "leveled_item",
            &self.core.leveled_item.map(openfnv_core::FormId::raw),
        )?;

        state.end()
    }
}

impl<'de> Deserialize<'de> for SavedInventoryStack {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(SavedInventoryStackVisitor)
    }
}

/// Map visitor decoding one flat saved inventory stack.
struct SavedInventoryStackVisitor;

impl<'de> Visitor<'de> for SavedInventoryStackVisitor {
    type Value = SavedInventoryStack;

    fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("a saved inventory stack map")
    }

    fn visit_map<D>(self, mut fields: D) -> Result<Self::Value, D::Error>
    where
        D: MapAccess<'de>,
    {
        let mut item = None;
        let mut count = None;
        let mut condition = None;
        let mut equipped = None;
        let mut owner = None;
        let mut leveled_item = None;

        while let Some(key) = fields.next_key::<String>()? {
            match key.as_str() {
                "item" => item = Some(openfnv_core::FormId::from_raw(fields.next_value()?)),
                "count" => count = Some(fields.next_value()?),
                "condition" => condition = Some(fields.next_value()?),
                "equipped" => equipped = Some(fields.next_value()?),
                "owner" => {
                    owner = fields.next_value::<Option<u32>>()?;
                }
                "leveled_item" => {
                    leveled_item = fields.next_value::<Option<u32>>()?;
                }
                _ => {
                    let _: serde::de::IgnoredAny = fields.next_value()?;
                }
            }
        }

        use serde::de::Error as _;

        let state = openfnv_data::InventoryItemState::new(
            count.ok_or_else(|| D::Error::missing_field("count"))?,
            condition.ok_or_else(|| D::Error::missing_field("condition"))?,
            equipped.ok_or_else(|| D::Error::missing_field("equipped"))?,
        );
        let core = openfnv_data::InventoryStackCore {
            item: item.ok_or_else(|| D::Error::missing_field("item"))?,
            state,
            owner: owner.map(openfnv_core::FormId::from_raw),
            leveled_item: leveled_item.map(openfnv_core::FormId::from_raw),
        };

        Ok(SavedInventoryStack { core })
    }
}
