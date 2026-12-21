// Shared blocker identifier schema for command derive validation and xtask checks.

/// Accepted `blocked = ...` subsystem identifiers for command declarations.
pub(crate) const BLOCKER_NAMES: &[&str] = &[
    "inventory",
    "quests",
    "combat",
    "ai",
    "ui",
    "renderer",
    "audio",
    "physics",
    "world",
    "settings",
    "script",
    "attachments",
    "ownership",
    "crime",
    "progression",
    "leveled_actors",
];

/// Returns whether one identifier names a tracked command prerequisite subsystem.
pub(crate) fn is_known_blocker(value: &str) -> bool {
    BLOCKER_NAMES.contains(&value)
}
