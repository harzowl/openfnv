//! Audit status and prerequisite classification for declared commands.

/// Audit status of one declared command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandStatus {
    /// Registered by a console handler or ObScript runtime command.
    Implemented,

    /// Requires a prerequisite subsystem tracked by a dedicated issue.
    Blocked,

    /// Engine, developer or retail-unused entry outside gameplay parity.
    Unused,

    /// Compiler parser keyword rather than a runtime command.
    Parser,
}

/// Prerequisite subsystem that blocks one declared command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandBlocker {
    /// Inventory, equipment, weapons and containers.
    Inventory,

    /// Quests, dialogue, notes, messages and script state.
    Quests,

    /// Combat, damage, weapons and VATS.
    Combat,

    /// AI processes, packages, detection and navigation.
    Ai,

    /// Menus, HUD, tutorials and interface flow.
    Ui,

    /// Rendering controls, effects and visual debug views.
    Renderer,

    /// Sound, music, radio and voice playback.
    Audio,

    /// Character mover, velocity, ragdoll and collision controls.
    Physics,

    /// World cells, forms and reference editing.
    World,

    /// Game settings and INI command support.
    Settings,

    /// ObScript math, time, random and additional argument primitives.
    Script,

    /// Attached reference and inventory item script execution.
    Attachments,

    /// Reference and cell ownership data and overrides.
    Ownership,

    /// Crime reports, witnesses and faction crime reactions.
    Crime,

    /// Player XP, progression, tag skills and hardcore state.
    Progression,

    /// Leveled actor lists, placement and actor naming data.
    LeveledActors,
}

impl CommandBlocker {
    /// Every prerequisite subsystem recognized in command declarations.
    pub const ALL: &'static [Self] = &[
        Self::Inventory,
        Self::Quests,
        Self::Combat,
        Self::Ai,
        Self::Ui,
        Self::Renderer,
        Self::Audio,
        Self::Physics,
        Self::World,
        Self::Settings,
        Self::Script,
        Self::Attachments,
        Self::Ownership,
        Self::Crime,
        Self::Progression,
        Self::LeveledActors,
    ];

    /// Returns the snake_case identifier accepted by `blocked = ...`.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Quests => "quests",
            Self::Combat => "combat",
            Self::Ai => "ai",
            Self::Ui => "ui",
            Self::Renderer => "renderer",
            Self::Audio => "audio",
            Self::Physics => "physics",
            Self::World => "world",
            Self::Settings => "settings",
            Self::Script => "script",
            Self::Attachments => "attachments",
            Self::Ownership => "ownership",
            Self::Crime => "crime",
            Self::Progression => "progression",
            Self::LeveledActors => "leveled_actors",
        }
    }

    /// Resolves a declared blocker identifier, returning `None` for an
    /// unknown subsystem name.
    #[must_use]
    pub fn from_id(value: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|blocker| blocker.id() == value)
    }

    /// Returns the dedicated prerequisite issue number for this blocker.
    #[must_use]
    pub const fn issue(self) -> u32 {
        match self {
            Self::Inventory => 412,
            Self::Quests => 413,
            Self::Combat => 414,
            Self::Ai => 415,
            Self::Ui => 416,
            Self::Renderer => 417,
            Self::Audio => 418,
            Self::Physics => 419,
            Self::World => 420,
            Self::Settings => 421,
            Self::Script => 422,
            Self::Attachments => 476,
            Self::Ownership => 479,
            Self::Crime => 480,
            Self::Progression => 481,
            Self::LeveledActors => 482,
        }
    }

    /// Returns the human-readable prerequisite subsystem name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Inventory => "inventory, equipment and containers",
            Self::Quests => "quests, dialogue and messages",
            Self::Combat => "combat, damage, weapons and VATS",
            Self::Ai => "AI, packages and navigation",
            Self::Ui => "menus, HUD and UI flow",
            Self::Renderer => "rendering, effects and visual debug views",
            Self::Audio => "audio and radio",
            Self::Physics => "physics character controls and collision queries",
            Self::World => "world cells, forms and reference editing",
            Self::Settings => "game settings and INI command support",
            Self::Script => "ObScript math, time, random and argument primitives",
            Self::Attachments => "attached reference and inventory item script execution",
            Self::Ownership => "reference and cell ownership state",
            Self::Crime => "crime reports, witnesses and faction crime reactions",
            Self::Progression => "player progression, XP, tag skills and hardcore state",
            Self::LeveledActors => "leveled actor lists, placement and actor naming data",
        }
    }

    /// Returns the public URL of the dedicated prerequisite issue.
    #[must_use]
    pub fn issue_url(self) -> String {
        format!("https://github.com/harzowl/openfnv/issues/{}", self.issue())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::CommandBlocker;

    #[test]
    fn every_blocker_identifier_round_trips() {
        let mut unique = HashSet::new();

        for &blocker in CommandBlocker::ALL {
            assert!(unique.insert(blocker.id()));
            assert_eq!(CommandBlocker::from_id(blocker.id()), Some(blocker));
        }

        assert_eq!(CommandBlocker::from_id("unknown"), None);
    }
}
