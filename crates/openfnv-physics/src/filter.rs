//! Packed Havok collision filters and the group decision.

/// The layer mask, the low seven bits.
const LAYER_MASK: u32 = 0x007f;

/// The body-part mask, five bits at bit 8.
const PART_MASK: u32 = 0x1f00;

/// Bit position of the body-part field in the collision filter.
const PART_SHIFT: u32 = 8;

/// The group mask, the high sixteen bits.
const GROUP_MASK: u32 = 0xffff_0000;

/// The group filter table index mask.
const TABLE_MASK: u32 = 0x1f;

/// Mask for the five-bit sub-part field.
const SUB_PART_MASK: u32 = 0x03e0;

/// Bit position of the sub-part field.
const SUB_PART_SHIFT: u32 = 5;

/// The number of layer-table rows.
const LAYER_COUNT: usize = 32;

/// One packed Havok collision filter word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollisionFilter {
    /// Raw packed filter word.
    ///
    /// Layer, part and group accessors unpack bit ranges from this value.
    raw: u32,
}

impl CollisionFilter {
    /// Wraps a raw filter word.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the original packed word for round-tripping Havok data.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the seven-bit layer.
    #[must_use]
    pub const fn layer(self) -> u8 {
        (self.raw & LAYER_MASK) as u8
    }

    /// Returns the five-bit body part.
    #[must_use]
    pub const fn part(self) -> u8 {
        ((self.raw & PART_MASK) >> PART_SHIFT) as u8
    }

    /// Returns the sixteen-bit group.
    #[must_use]
    pub const fn group(self) -> u16 {
        (self.raw >> 16) as u16
    }
}

/// Havok's group filter table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupFilter {
    /// One 32-bit layer mask per table row, always `LAYER_COUNT` entries long.
    ///
    /// Row `n` holds the enabled collision bits enabled for layer `n`; entries
    /// are never added or removed after construction.
    table: Vec<u32>,
}

impl Default for GroupFilter {
    fn default() -> Self {
        Self {
            table: vec![u32::MAX; LAYER_COUNT],
        }
    }
}

impl GroupFilter {
    /// Creates a filter with every layer pair enabled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether two filters collide.
    #[must_use]
    pub fn collides(&self, first: CollisionFilter, second: CollisionFilter) -> bool {
        self.collides_raw(first.raw(), second.raw())
    }

    /// Returns whether two raw filter words collide.
    ///
    /// Words in the same group use the sub-part rule; every other pair indexes
    /// the table by the low five bits.
    #[must_use]
    pub fn collides_raw(&self, first: u32, second: u32) -> bool {
        if (first ^ second) & GROUP_MASK == 0 && first & GROUP_MASK != 0 {
            if ((second >> SUB_PART_SHIFT) ^ first) & SUB_PART_MASK == 0 {
                return false;
            }

            if ((first >> SUB_PART_SHIFT) ^ second) & SUB_PART_MASK == 0 {
                return false;
            }

            return true;
        }

        let row = (first & TABLE_MASK) as usize;
        let column = second & TABLE_MASK;

        self.table
            .get(row)
            .is_some_and(|mask| mask & (1 << column) != 0)
    }

    /// Disables collisions between two table layers in both directions.
    pub fn disable_pair(&mut self, first: u8, second: u8) {
        let first = usize::from(first) & (LAYER_COUNT - 1);
        let second = usize::from(second) & (LAYER_COUNT - 1);

        self.table[first] &= !(1 << second);
        self.table[second] &= !(1 << first);
    }

    /// Enables collisions between all pairs selected by two layer bitfields.
    pub fn enable_bitfield(&mut self, first: u32, second: u32) {
        for (row, mask) in self.table.iter_mut().enumerate() {
            let bit = 1u32 << row;

            if first & bit != 0 {
                *mask |= second;
            }

            if second & bit != 0 {
                *mask |= first;
            }
        }
    }
}
