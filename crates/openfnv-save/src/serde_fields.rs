//! Serde field adapters for domain types that do not depend on serde.

/// Serializes a `FormId` as its raw 32-bit value.
pub(crate) mod form_id {
    use openfnv_core::FormId;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes the raw FormID value.
    pub(crate) fn serialize<S>(value: &FormId, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u32(value.raw())
    }

    /// Reads the raw FormID value.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<FormId, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = u32::deserialize(deserializer)?;

        Ok(FormId::from_raw(raw))
    }
}

/// Serializes an optional `FormId` as a raw number or null.
pub(crate) mod option_form_id {
    use openfnv_core::FormId;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes the raw FormID or null.
    pub(crate) fn serialize<S>(value: &Option<FormId>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(form) => serializer.serialize_some(&form.raw()),
            None => serializer.serialize_none(),
        }
    }

    /// Reads an optional raw FormID.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Option<FormId>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Option::<u32>::deserialize(deserializer)?;

        Ok(raw.map(FormId::from_raw))
    }
}

/// Serializes a `CellGrid` as named grid fields.
pub(crate) mod cell_grid {
    use openfnv_data::CellGrid;
    use serde::ser::SerializeStruct;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Fields stored for one exterior grid.
    #[derive(Deserialize)]
    struct GridFields {
        /// Grid X coordinate.
        x: i32,

        /// Grid Y coordinate.
        y: i32,
    }

    /// Writes the grid coordinates.
    pub(crate) fn serialize<S>(value: &CellGrid, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("CellGrid", 2)?;

        state.serialize_field("x", &value.x)?;
        state.serialize_field("y", &value.y)?;

        state.end()
    }

    /// Reads the grid coordinates.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<CellGrid, D::Error>
    where
        D: Deserializer<'de>,
    {
        let fields = GridFields::deserialize(deserializer)?;

        Ok(CellGrid {
            x: fields.x,
            y: fields.y,
        })
    }
}

/// Serializes a `Transform` as its stable flat six-component save encoding.
///
/// The save format is an encoding boundary; runtime state keeps `Transform`
/// and `Rotation` as the owners of position and orientation.
pub(crate) mod transform {
    use openfnv_data::{Position, Rotation, Transform};
    use serde::de::{self, MapAccess, Visitor};
    use serde::ser::SerializeStruct;
    use serde::{Deserializer, Serializer};

    /// Writes the six transform components.
    pub(crate) fn serialize<S>(value: &Transform, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Transform", 6)?;

        state.serialize_field("x", &value.position.x)?;
        state.serialize_field("y", &value.position.y)?;
        state.serialize_field("z", &value.position.z)?;
        state.serialize_field("pitch", &value.rotation.pitch)?;
        state.serialize_field("roll", &value.rotation.roll)?;
        state.serialize_field("yaw", &value.rotation.yaw)?;

        state.end()
    }

    /// Reads the six transform components.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Transform, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(TransformVisitor)
    }

    /// Visitor reading the named transform map.
    struct TransformVisitor;

    impl<'de> Visitor<'de> for TransformVisitor {
        type Value = Transform;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                formatter,
                "a transform map with x, y, z, pitch, roll and yaw"
            )
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
            M: MapAccess<'de>,
        {
            let mut x = None;
            let mut y = None;
            let mut z = None;
            let mut pitch = None;
            let mut roll = None;
            let mut yaw = None;

            while let Some(key) = map.next_key::<String>()? {
                match key.as_str() {
                    "x" => x = Some(map.next_value()?),
                    "y" => y = Some(map.next_value()?),
                    "z" => z = Some(map.next_value()?),
                    "pitch" => pitch = Some(map.next_value()?),
                    "roll" => roll = Some(map.next_value()?),
                    "yaw" => yaw = Some(map.next_value()?),
                    _ => {
                        let _: de::IgnoredAny = map.next_value()?;
                    }
                }
            }

            let position = Position::new(
                x.ok_or_else(|| de::Error::missing_field("x"))?,
                y.ok_or_else(|| de::Error::missing_field("y"))?,
                z.ok_or_else(|| de::Error::missing_field("z"))?,
            );
            let rotation = Rotation {
                pitch: pitch.ok_or_else(|| de::Error::missing_field("pitch"))?,
                roll: roll.ok_or_else(|| de::Error::missing_field("roll"))?,
                yaw: yaw.ok_or_else(|| de::Error::missing_field("yaw"))?,
            };

            Ok(Transform::new(position, rotation))
        }
    }
}

/// Serializes a list of actor values as engine index bytes.
pub(crate) mod actor_value_list {
    use openfnv_data::ActorValue;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes the actor-value engine indices.
    pub(crate) fn serialize<S>(value: &[ActorValue], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(value.iter().map(|entry| entry.index()))
    }

    /// Reads actor-value engine indices.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Vec<ActorValue>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Vec::<u8>::deserialize(deserializer)?;

        raw.into_iter()
            .map(|index| {
                ActorValue::from_index(i32::from(index))
                    .ok_or_else(|| serde::de::Error::custom("unknown actor-value index"))
            })
            .collect()
    }
}

/// Serializes a list of FormIDs as raw numbers.
pub(crate) mod form_id_list {
    use openfnv_core::FormId;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes the raw FormID values.
    pub(crate) fn serialize<S>(value: &[FormId], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(value.iter().map(|form| form.raw()))
    }

    /// Reads raw FormID values.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Vec<FormId>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Vec::<u32>::deserialize(deserializer)?;

        Ok(raw.into_iter().map(FormId::from_raw).collect())
    }
}

/// Serializes a `ByteRgba` colour as one packed `0xRRGGBBAA` integer.
pub(crate) mod byte_rgba {
    use openfnv_data::ByteRgba;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes the packed colour word.
    pub(crate) fn serialize<S>(value: &ByteRgba, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let packed = u32::from_be_bytes([value.red, value.green, value.blue, value.alpha]);

        serializer.serialize_u32(packed)
    }

    /// Reads the packed colour word.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<ByteRgba, D::Error>
    where
        D: Deserializer<'de>,
    {
        let packed = u32::deserialize(deserializer)?;
        let [red, green, blue, alpha] = packed.to_be_bytes();

        Ok(ByteRgba {
            red,
            green,
            blue,
            alpha,
        })
    }
}

/// Serializes an optional `Transform` as null or the flat six-component map.
pub(crate) mod option_transform {
    use openfnv_data::Transform;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes null or the transform value.
    pub(crate) fn serialize<S>(value: &Option<Transform>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(value) => serializer.serialize_some(&TransformValue { value: *value }),
            None => serializer.serialize_none(),
        }
    }

    /// Helper wrapper that delegates to the flat transform adapter.
    struct TransformValue {
        /// Wrapped transform written to the flat wire map.
        value: Transform,
    }

    impl serde::Serialize for TransformValue {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            super::transform::serialize(&self.value, serializer)
        }
    }

    /// Rebuilds an optional transform from its flat wire map.
    pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Option<Transform>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Option::<TransformValueOwned>::deserialize(deserializer)?;

        Ok(value.map(|entry| entry.value))
    }

    /// Owned transform wrapper for optional deserialization.
    struct TransformValueOwned {
        /// Owned transform read from the wire.
        value: Transform,
    }

    impl<'de> Deserialize<'de> for TransformValueOwned {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let value = super::transform::deserialize(deserializer)?;

            Ok(Self { value })
        }
    }
}
