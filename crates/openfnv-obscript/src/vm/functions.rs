//! Implemented gameplay function opcodes and support screening.

/// Returns whether a gameplay function index is in this runtime slice.
pub(crate) const fn function_supported(index: u16) -> bool {
    matches!(
        index,
        FUNCTION_GET_DISTANCE
            | FUNCTION_GET_POS
            | FUNCTION_SET_POS
            | FUNCTION_GET_ANGLE
            | FUNCTION_SET_ANGLE
            | FUNCTION_GET_SECONDS_PASSED
            | FUNCTION_GET_SCALE
            | FUNCTION_ENABLE
            | FUNCTION_DISABLE
            | FUNCTION_GET_DISABLED
            | FUNCTION_IS_RAINING
            | FUNCTION_IS_SNOWING
            | FUNCTION_GET_CURRENT_WEATHER_PERCENT
            | FUNCTION_GET_IS_CURRENT_WEATHER
            | FUNCTION_MOVE_TO
            | FUNCTION_GET_SELF
            | FUNCTION_SET_WEATHER
            | FUNCTION_FORCE_WEATHER
            | FUNCTION_RELEASE_WEATHER_OVERRIDE
            | FUNCTION_IS_IN_INTERIOR
            | FUNCTION_SET_SCALE
            | FUNCTION_SET_QUEST_DELAY
    )
}

/// `GetDistance` function index.
pub(crate) const FUNCTION_GET_DISTANCE: u16 = 0x001;

/// `GetPos` function index.
pub(crate) const FUNCTION_GET_POS: u16 = 0x006;

/// `SetPos` function index.
pub(crate) const FUNCTION_SET_POS: u16 = 0x007;

/// `GetAngle` function index.
pub(crate) const FUNCTION_GET_ANGLE: u16 = 0x008;

/// `SetAngle` function index.
pub(crate) const FUNCTION_SET_ANGLE: u16 = 0x009;

/// `GetSecondsPassed` function index.
pub(crate) const FUNCTION_GET_SECONDS_PASSED: u16 = 0x00c;

/// `GetScale` function index.
pub(crate) const FUNCTION_GET_SCALE: u16 = 0x018;

/// `Enable` function index.
pub(crate) const FUNCTION_ENABLE: u16 = 0x021;

/// `Disable` function index.
pub(crate) const FUNCTION_DISABLE: u16 = 0x022;

/// `GetDisabled` function index.
pub(crate) const FUNCTION_GET_DISABLED: u16 = 0x023;

/// `IsRaining` function index.
pub(crate) const FUNCTION_IS_RAINING: u16 = 0x03e;

/// `IsSnowing` function index.
pub(crate) const FUNCTION_IS_SNOWING: u16 = 0x04b;

/// `GetCurrentWeatherPercent` function index.
pub(crate) const FUNCTION_GET_CURRENT_WEATHER_PERCENT: u16 = 0x094;

/// `GetIsCurrentWeather` function index.
pub(crate) const FUNCTION_GET_IS_CURRENT_WEATHER: u16 = 0x095;

/// `MoveTo` function index (canonical name `MoveToMarker`).
pub(crate) const FUNCTION_MOVE_TO: u16 = 0x09e;

/// `GetSelf` function index.
pub(crate) const FUNCTION_GET_SELF: u16 = 0x0ce;

/// `SetWeather` function index.
pub(crate) const FUNCTION_SET_WEATHER: u16 = 0x104;

/// `ForceWeather` function index.
pub(crate) const FUNCTION_FORCE_WEATHER: u16 = 0x12d;

/// `SetScale` function index.
pub(crate) const FUNCTION_SET_SCALE: u16 = 0x13c;

/// `IsInInterior` function index.
pub(crate) const FUNCTION_IS_IN_INTERIOR: u16 = 0x12c;

/// `ReleaseWeatherOverride` function index.
pub(crate) const FUNCTION_RELEASE_WEATHER_OVERRIDE: u16 = 0x158;

/// `SetQuestDelay` function index.
pub(crate) const FUNCTION_SET_QUEST_DELAY: u16 = 0x1dc;
