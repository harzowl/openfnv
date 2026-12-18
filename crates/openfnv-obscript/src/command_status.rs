//! Audit status and prerequisite classification for command-table rows.

/// Audit status of one retail command-table entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl CommandStatus {
    /// Parses a metadata status field.
    pub(crate) fn parse(value: &str) -> Result<Self, ()> {
        match value {
            "implemented" => Ok(Self::Implemented),
            "blocked" => Ok(Self::Blocked),
            "unused" => Ok(Self::Unused),
            "parser" => Ok(Self::Parser),
            _ => Err(()),
        }
    }
}

/// Prerequisite subsystem that blocks one command-table entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// Parses a blocker token from the metadata table.
    pub(crate) fn parse(value: &str) -> Result<Self, ()> {
        match value {
            "inventory" => Ok(Self::Inventory),
            "quests" => Ok(Self::Quests),
            "combat" => Ok(Self::Combat),
            "ai" => Ok(Self::Ai),
            "ui" => Ok(Self::Ui),
            "renderer" => Ok(Self::Renderer),
            "audio" => Ok(Self::Audio),
            "physics" => Ok(Self::Physics),
            "world" => Ok(Self::World),
            "settings" => Ok(Self::Settings),
            "script" => Ok(Self::Script),
            "attachments" => Ok(Self::Attachments),
            "ownership" => Ok(Self::Ownership),
            "crime" => Ok(Self::Crime),
            "progression" => Ok(Self::Progression),
            "leveled_actors" => Ok(Self::LeveledActors),
            _ => Err(()),
        }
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
