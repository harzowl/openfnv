//! Typed scalar arguments for declarative script commands.

/// Scalar `f64` argument for the `condition` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ConditionArg {
    /// Decoded argument value.
    value: f64,
}

impl ConditionArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for ConditionArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `delta` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DeltaArg {
    /// Decoded argument value.
    value: i32,
}

impl DeltaArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for DeltaArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `distance` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DistanceArg {
    /// Decoded argument value.
    value: i32,
}

impl DistanceArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for DistanceArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `first` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FirstArg {
    /// Decoded argument value.
    value: i32,
}

impl FirstArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for FirstArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `amount` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FloatAmountArg {
    /// Decoded argument value.
    value: f64,
}

impl FloatAmountArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for FloatAmountArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `health_percent` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HealthPercentArg {
    /// Decoded argument value.
    value: f64,
}

impl HealthPercentArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for HealthPercentArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `level` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LevelArg {
    /// Decoded argument value.
    value: i32,
}

impl LevelArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for LevelArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `objective` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ObjectiveArg {
    /// Decoded argument value.
    value: i32,
}

impl ObjectiveArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for ObjectiveArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `f64` argument for the `offset_y` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ShiftYArg {
    /// Decoded argument value.
    value: f64,
}

impl ShiftYArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> f64 {
        self.value
    }
}

impl From<f64> for ShiftYArg {
    fn from(value: f64) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `quantity` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct QuantityArg {
    /// Decoded argument value.
    value: i32,
}

impl QuantityArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for QuantityArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `rank` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RankArg {
    /// Decoded argument value.
    value: i32,
}

impl RankArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for RankArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `second_friend` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SecondFriendArg {
    /// Decoded argument value.
    value: i32,
}

impl SecondFriendArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SecondFriendArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `slot` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SlotArg {
    /// Decoded argument value.
    value: i32,
}

impl SlotArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for SlotArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `state` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StateArg {
    /// Decoded argument value.
    value: i32,
}

impl StateArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for StateArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

/// Scalar `i32` argument for the `unequip_flag` command field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct UnequipFlagArg {
    /// Decoded argument value.
    value: i32,
}

impl UnequipFlagArg {
    /// Returns the decoded argument value.
    #[must_use]
    pub(crate) const fn value(self) -> i32 {
        self.value
    }
}

impl From<i32> for UnequipFlagArg {
    fn from(value: i32) -> Self {
        Self { value }
    }
}
