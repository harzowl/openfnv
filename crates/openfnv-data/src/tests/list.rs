//! Shared synthetic test data builders.

/// Builds a `WLST`/`RDWT` weather list from `(weather, chance)` pairs.
pub(crate) fn weather_list(entries: &[(u32, u32)]) -> Vec<u8> {
    let mut data = Vec::with_capacity(entries.len() * 12);

    for (weather, chance) in entries {
        data.extend_from_slice(&weather.to_le_bytes());
        data.extend_from_slice(&chance.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
    }

    data
}
