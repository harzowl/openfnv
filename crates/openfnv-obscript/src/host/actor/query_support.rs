//! Helper computations shared by actor query implementations.

use openfnv_core::FormId;

use super::HostAdapter;
use super::support::{actor_base, faction_map};

/// Returns whether the actor is female, including a runtime sex override.
pub(super) fn actor_is_female(host: &HostAdapter<'_>, form: FormId) -> bool {
    if form == super::PLAYER_REFERENCE {
        return !host.shared.presentation.player.sex_male;
    }

    if let Some(override_value) = host
        .shared
        .actor_state
        .actors
        .get(&form)
        .and_then(|state| state.sex_override)
    {
        return override_value;
    }

    actor_base(host.world, form).is_some_and(|base| base.is_female())
}

/// Sums major or minor crimes across an actor's factions.
pub(super) fn crime_total(host: &HostAdapter<'_>, form: FormId, major: bool) -> i32 {
    let map = faction_map(host.world, host.shared, form);

    map.keys().fold(0i32, |total, faction| {
        let state = host.shared.actor_state.faction_states.get(faction);
        let count = if major {
            state.map_or(0, |state| state.major_crime)
        } else {
            state.map_or(0, |state| state.minor_crime)
        };

        total.saturating_add(count)
    })
}

/// Returns whether two actors belong to at least one shared faction.
pub(super) fn same_faction(host: &HostAdapter<'_>, left: FormId, right: FormId) -> bool {
    let map = faction_map(host.world, host.shared, left);

    map.keys()
        .any(|faction| super::support::in_faction(host.world, host.shared, right, *faction))
}
