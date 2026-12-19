//! Combined actor host surface implemented by script hosts.

mod edit;
mod faction_edit;
mod faction_query;
mod faction_query_impl;
mod query;
mod query_impl;
mod query_support;
mod state;
pub(crate) mod support;
mod values;

pub use self::edit::{ActorFactionEditHost, ActorStateEditHost, ActorValueEditHost};
pub use self::faction_query::ActorFactionQueryHost;
pub use self::query::ActorQueryHost;
pub(crate) use super::{HostAdapter, PLAYER_REFERENCE};

/// Actor commands spanning queries, values, state and factions.
pub trait ActorHost:
    ActorQueryHost
    + ActorFactionQueryHost
    + ActorValueEditHost
    + ActorStateEditHost
    + ActorFactionEditHost
{
}

impl<T> ActorHost for T where
    T: ActorQueryHost
        + ActorFactionQueryHost
        + ActorValueEditHost
        + ActorStateEditHost
        + ActorFactionEditHost
{
}
