//! Implemented gameplay function opcodes and support screening.

/// Implemented gameplay function opcodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum FunctionCode {
    /// `GetDistance` function.
    GetDistance = 0x001,

    /// `GetPos` function.
    GetPos = 0x006,

    /// `SetPos` function.
    SetPos = 0x007,

    /// `GetAngle` function.
    GetAngle = 0x008,

    /// `SetAngle` function.
    SetAngle = 0x009,

    /// `GetSecondsPassed` function.
    GetSecondsPassed = 0x00c,

    /// `GetScale` function.
    GetScale = 0x018,

    /// `Enable` function.
    Enable = 0x021,

    /// `Disable` function.
    Disable = 0x022,

    /// `GetDisabled` function.
    GetDisabled = 0x023,

    /// `IsRaining` function.
    IsRaining = 0x03e,

    /// `IsSnowing` function.
    IsSnowing = 0x04b,

    /// `GetCurrentWeatherPercent` function.
    GetCurrentWeatherPercent = 0x094,

    /// `GetIsCurrentWeather` function.
    GetIsCurrentWeather = 0x095,

    /// `MoveTo` function (canonical name `MoveToMarker`).
    MoveTo = 0x09e,

    /// `GetSelf` function.
    GetSelf = 0x0ce,

    /// `SetWeather` function.
    SetWeather = 0x104,

    /// `ForceWeather` function.
    ForceWeather = 0x12d,

    /// `SetScale` function.
    SetScale = 0x13c,

    /// `IsInInterior` function.
    IsInInterior = 0x12c,

    /// `ReleaseWeatherOverride` function.
    ReleaseWeatherOverride = 0x158,

    /// `SetQuestDelay` function.
    SetQuestDelay = 0x1dc,
}

impl FunctionCode {
    /// Decodes a gameplay function index.
    pub(crate) const fn from_index(index: u16) -> Option<Self> {
        Some(match index {
            0x001 => Self::GetDistance,
            0x006 => Self::GetPos,
            0x007 => Self::SetPos,
            0x008 => Self::GetAngle,
            0x009 => Self::SetAngle,
            0x00c => Self::GetSecondsPassed,
            0x018 => Self::GetScale,
            0x021 => Self::Enable,
            0x022 => Self::Disable,
            0x023 => Self::GetDisabled,
            0x03e => Self::IsRaining,
            0x04b => Self::IsSnowing,
            0x094 => Self::GetCurrentWeatherPercent,
            0x095 => Self::GetIsCurrentWeather,
            0x09e => Self::MoveTo,
            0x0ce => Self::GetSelf,
            0x104 => Self::SetWeather,
            0x12d => Self::ForceWeather,
            0x13c => Self::SetScale,
            0x12c => Self::IsInInterior,
            0x158 => Self::ReleaseWeatherOverride,
            0x1dc => Self::SetQuestDelay,
            _ => return None,
        })
    }
}

/// Returns whether a gameplay function index is in this runtime slice.
pub(crate) const fn function_supported(index: u16) -> bool {
    FunctionCode::from_index(index).is_some()
}
