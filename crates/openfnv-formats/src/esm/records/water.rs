//! Water-type and placeable-water record values.

use crate::FormId;

use super::super::game_string::GameString;
use super::ObjectBounds;

/// An RGBA colour from a water record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterColor {
    /// Red channel.
    pub red: u8,

    /// Green channel.
    pub green: u8,

    /// Blue channel.
    pub blue: u8,

    /// Alpha channel.
    pub alpha: u8,
}

impl WaterColor {
    /// The fallback shallow colour.
    pub const DEFAULT_SHALLOW: Self = Self {
        red: 40,
        green: 80,
        blue: 120,
        alpha: 255,
    };

    /// The fallback deep colour.
    pub const DEFAULT_DEEP: Self = Self {
        red: 20,
        green: 48,
        blue: 80,
        alpha: 255,
    };

    /// The fallback reflection colour.
    pub const DEFAULT_REFLECTION: Self = Self {
        red: 16,
        green: 32,
        blue: 48,
        alpha: 255,
    };
}

/// A `WATR` water type.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterType {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The opacity byte from `ANAM`.
    pub opacity: u8,

    /// The flags byte from `FNAM`.
    pub flags: u8,

    /// The damage per second from `DATA`.
    pub damage: u16,

    /// The shallow colour.
    pub shallow: WaterColor,

    /// The deep colour.
    pub deep: WaterColor,

    /// The reflection colour.
    pub reflection: WaterColor,

    /// Above-water fog near distance.
    pub fog_near: f32,

    /// Above-water fog far distance.
    pub fog_far: f32,

    /// Above-water fog amount.
    pub fog_amount: f32,
}

impl WaterType {
    /// Returns the fallback water type used when no `WATR` resolves.
    #[must_use]
    pub fn fallback() -> Self {
        Self {
            form_id: FormId::from_raw(0),
            editor_id: None,
            opacity: 128,
            flags: 0,
            damage: 0,
            shallow: WaterColor::DEFAULT_SHALLOW,
            deep: WaterColor::DEFAULT_DEEP,
            reflection: WaterColor::DEFAULT_REFLECTION,
            fog_near: 0.0,
            fog_far: 0.0,
            fog_amount: 0.0,
        }
    }
}

/// A `PWAT` placeable-water record.
///
/// The object bounds describe the water quad in game units. The reference
/// placement scales and rotates that quad, and `DNAM` names the water type.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceableWater {
    /// The water quad bounds from `OBND`.
    pub bounds: Option<ObjectBounds>,

    /// The file-local FormID.
    pub form_id: FormId,

    /// The model path from `MODL`.
    pub model: Option<GameString>,

    /// The `WATR` FormID from `DNAM`.
    pub water_type: Option<FormId>,
}
