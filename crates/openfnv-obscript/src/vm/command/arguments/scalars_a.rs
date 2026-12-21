//! Typed scalar arguments for declarative script commands.

/// Scalar `i32` argument for the `amount` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AmountArg {
    /// Decoded argument value.
    value: i32,
}

impl AmountArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for AmountArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `count` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CountArg {
    /// Decoded argument value.
    value: i32,
}

impl CountArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for CountArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `direction` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HeadingArg {
    /// Decoded argument value.
    value: i32,
}

impl HeadingArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for HeadingArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `duration` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DurationArg {
    /// Decoded argument value.
    value: f64,
}

impl DurationArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for DurationArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `first_friend` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FirstFriendArg {
    /// Decoded argument value.
    value: i32,
}

impl FirstFriendArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for FirstFriendArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FloatFlagArg {
    /// Decoded argument value.
    value: f64,
}

impl FloatFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for FloatFlagArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `keep_owner` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct KeepOwnerArg {
    /// Decoded argument value.
    value: i32,
}

impl KeepOwnerArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for KeepOwnerArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `message_flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MessageFlagArg {
    /// Decoded argument value.
    value: i32,
}

impl MessageFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for MessageFlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `offset` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ShiftArg {
    /// Decoded argument value.
    value: i32,
}

impl ShiftArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for ShiftArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `offset_z` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ShiftZArg {
    /// Decoded argument value.
    value: f64,
}

impl ShiftZArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for ShiftZArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `quiet` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct QuietArg {
    /// Decoded argument value.
    value: i32,
}

impl QuietArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for QuietArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `retain_ownership` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RetainOwnershipArg {
    /// Decoded argument value.
    value: i32,
}

impl RetainOwnershipArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for RetainOwnershipArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `silent` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SilentArg {
    /// Decoded argument value.
    value: i32,
}

impl SilentArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SilentArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `spawn_count` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpawnCountArg {
    /// Decoded argument value.
    value: i32,
}

impl SpawnCountArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SpawnCountArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `target` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TargetArg {
    /// Decoded argument value.
    value: i32,
}

impl TargetArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for TargetArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `value` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ValueArg {
    /// Decoded argument value.
    value: i32,
}

impl ValueArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for ValueArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}
