//! Combined actor host surface implemented by script hosts.

use super::actor_edit::{ActorFactionEditHost, ActorStateEditHost, ActorValueEditHost};
use super::actor_faction_query::ActorFactionQueryHost;
use super::actor_query::ActorQueryHost;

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
