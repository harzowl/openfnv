//! Havok collision filter decoding.

/// The packed Havok filter word.
///
/// The low seven bits are the collision layer, bits 8 through 12 are the actor
/// part number, and bits 16 through 31 are the collision group. Bits 13 through
/// 15 are flags rather than part of the layer. The game masks the layer byte
/// with `0x7f`, so bit 7 is not a layer bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CollisionFilter {
    raw: u32,
}

impl CollisionFilter {
    /// Mask for the collision layer.
    const LAYER_MASK: u32 = 0x0000_007f;

    /// Shift that moves the actor part number into the low byte.
    const PART_SHIFT: u32 = 8;

    /// Mask for the actor part number after shifting.
    const PART_MASK: u32 = 0x0000_001f;

    /// Shift that moves the collision group into the low word.
    const GROUP_SHIFT: u32 = 16;

    /// Mask for the collision group after shifting.
    const GROUP_MASK: u32 = 0x0000_ffff;

    /// Bit 13: the MOPP tree was scaled.
    const MOPP_SCALED: u32 = 1 << 13;

    /// Bit 14: the shape does not collide.
    const NO_COLLISION: u32 = 1 << 14;

    /// Bit 15: the filter belongs to a linked group.
    const LINKED_GROUP: u32 = 1 << 15;

    /// Wraps a raw filter word.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the raw packed word.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the collision layer in bits 0 through 6.
    #[must_use]
    pub const fn layer(self) -> u8 {
        (self.raw & Self::LAYER_MASK) as u8
    }

    /// Returns the actor part number in bits 8 through 12.
    #[must_use]
    pub const fn part(self) -> u8 {
        ((self.raw >> Self::PART_SHIFT) & Self::PART_MASK) as u8
    }

    /// Returns the collision group in bits 16 through 31.
    #[must_use]
    pub const fn group(self) -> u16 {
        ((self.raw >> Self::GROUP_SHIFT) & Self::GROUP_MASK) as u16
    }

    /// Returns whether bit 13 marks a scaled MOPP tree.
    #[must_use]
    pub const fn mopp_scaled(self) -> bool {
        self.raw & Self::MOPP_SCALED != 0
    }

    /// Returns whether bit 14 disables collision.
    #[must_use]
    pub const fn no_collision(self) -> bool {
        self.raw & Self::NO_COLLISION != 0
    }

    /// Returns whether bit 15 links this filter to a group.
    #[must_use]
    pub const fn linked_group(self) -> bool {
        self.raw & Self::LINKED_GROUP != 0
    }
}

/// Returns whether a Fallout layer is part of the static walking world.
///
/// Layers 4, 10, 14, 26, and 28 are dynamic content in general. They are only
/// accepted after the body itself has passed the fixed-or-keyframed motion
/// check, so a movable clutter body is still rejected.
pub(crate) const fn is_world_layer(layer: u8) -> bool {
    matches!(layer, 1 | 2 | 3 | 4 | 9 | 10 | 13 | 14 | 17 | 26 | 27 | 28)
}
