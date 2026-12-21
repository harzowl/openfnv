//! Typed scalar arguments for declarative script commands.

/// Scalar `i32` argument for the `body_part` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BodyPartArg {
    /// Decoded argument value.
    value: i32,
}

impl BodyPartArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for BodyPartArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `delay` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DelayArg {
    /// Decoded argument value.
    value: f64,
}

impl DelayArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for DelayArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `dismember` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DismemberArg {
    /// Decoded argument value.
    value: i32,
}

impl DismemberArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for DismemberArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `equipped_flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EquippedFlagArg {
    /// Decoded argument value.
    value: i32,
}

impl EquippedFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for EquippedFlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FlagArg {
    /// Decoded argument value.
    value: i32,
}

impl FlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for FlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `form_type` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FormTypeArg {
    /// Decoded argument value.
    value: i32,
}

impl FormTypeArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for FormTypeArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `keep_ownership` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct KeepOwnershipArg {
    /// Decoded argument value.
    value: i32,
}

impl KeepOwnershipArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for KeepOwnershipArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `no_message` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NoMessageArg {
    /// Decoded argument value.
    value: i32,
}

impl NoMessageArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for NoMessageArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `offset_x` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ShiftXArg {
    /// Decoded argument value.
    value: f64,
}

impl ShiftXArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for ShiftXArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `orientation` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct OrientationArg {
    /// Decoded argument value.
    value: i32,
}

impl OrientationArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for OrientationArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `quiet_flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct QuietFlagArg {
    /// Decoded argument value.
    value: i32,
}

impl QuietFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for QuietFlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `second` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SecondArg {
    /// Decoded argument value.
    value: i32,
}

impl SecondArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SecondArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `silent_flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SilentFlagArg {
    /// Decoded argument value.
    value: i32,
}

impl SilentFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SilentFlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `stage` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StageArg {
    /// Decoded argument value.
    value: i32,
}

impl StageArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for StageArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `teammate` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TeammateArg {
    /// Decoded argument value.
    value: i32,
}

impl TeammateArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }

    /// Acknowledges the selector currently ignored by perk commands.
    pub(crate) fn acknowledge(self) {
        let _ = self.value();
    }
}

impl From<i32> for TeammateArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}
