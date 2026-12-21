//! Player profile and script-action records shared by runtime and host.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::{ActorAttributes, ActorValue};

pub use openfnv_data::DisabledControls;

/// Name, sex, Hardcore and progression fields shown in the player profile.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileProgression {
    /// Player full name returned by name entry and saved in headers.
    pub name: String,

    /// Whether the player is male (`Player.SexChange male`).
    pub sex_male: bool,

    /// Whether Hardcore mode is enabled.
    pub hardcore: bool,

    /// Player level.
    pub level: u32,

    /// Current experience points.
    pub xp: u32,

    /// Whether the player is currently in character generation.
    pub in_chargen: bool,
}

/// Player identity and character-creation state visible to scripts.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerProfile {
    /// Name, sex, Hardcore and progression fields.
    pub progression: ProfileProgression,

    /// Player race form selected in the appearance screen.
    pub race: FormId,

    /// Allocated SPECIAL attributes.
    pub special: ActorAttributes,

    /// Tagged skills in slot order (up to three).
    pub tag_skills: Vec<ActorValue>,

    /// Selected trait perk forms (up to two).
    pub traits: Vec<FormId>,
}

impl Deref for PlayerProfile {
    type Target = ProfileProgression;

    fn deref(&self) -> &Self::Target {
        &self.progression
    }
}

impl DerefMut for PlayerProfile {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.progression
    }
}

impl Default for PlayerProfile {
    fn default() -> Self {
        Self {
            progression: ProfileProgression {
                name: "Courier".to_string(),
                sex_male: true,
                hardcore: false,
                level: 1,
                xp: 0,
                in_chargen: false,
            },
            race: FormId::from_raw(0x0000_0019),
            special: ActorAttributes {
                strength: 5,
                perception: 5,
                endurance: 5,
                charisma: 5,
                intelligence: 5,
                agility: 5,
                luck: 5,
            },
            tag_skills: Vec::new(),
            traits: Vec::new(),
        }
    }
}

/// Optional flags argument passed with a message-box request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MessageFlags {
    /// Optional flags argument.
    pub flags: i32,
}

/// Editor ID of an idle animation requested for one actor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdleEditorId {
    /// Idle editor ID.
    pub idle: String,
}

/// One UI or presentation request raised by a script command.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptAction {
    /// Show a modal message box and wait for `GetButtonPressed`.
    ShowMessage {
        /// Message form displayed.
        message: FormId,

        /// Optional flags argument.
        flags: MessageFlags,
    },

    /// Open the centered player name entry dialog.
    RequestPlayerName,

    /// Open the appearance editor.
    ShowRaceMenu,

    /// Open the tag-skill selection screen.
    SetTagSkills {
        /// Number of tags to assign.
        count: i32,

        /// Whether the selection screen is shown.
        show_menu: bool,
    },

    /// Open the SPECIAL allocator with the given budget.
    ShowLoveTesterMenu {
        /// Allocation points shared across the seven SPECIAL attributes.
        budget: i32,
    },

    /// Open the trait selection screen.
    ShowTraitMenu,

    /// Create the stage-55 opening autosave.
    Autosave,

    /// Play one topic line from a speaker.
    SayTo {
        /// Speaking reference.
        speaker: FormId,

        /// Listening reference.
        target: FormId,

        /// Topic form started.
        topic: FormId,
    },

    /// Start a conversation with an actor.
    StartConversation {
        /// Speaking reference.
        speaker: FormId,

        /// Optional conversation partner reference form.
        target: Option<FormId>,

        /// Optional starting topic.
        topic: Option<FormId>,
    },

    /// Push a music selection onto the audio request queue.
    PlayMusic {
        /// Music form requested.
        music: FormId,
    },

    /// Push a screen effect onto the active modifier list.
    ApplyImageSpaceModifier {
        /// Screen-effect form added to or removed from the active list.
        modifier: FormId,

        /// Optional duration in seconds.
        duration: Option<f32>,
    },

    /// Remove a screen effect from the active modifier list.
    RemoveImageSpaceModifier {
        /// Screen-effect form added to or removed from the active list.
        modifier: FormId,
    },

    /// Play an idle on one actor.
    PlayIdle {
        /// Actor playing the idle.
        actor: FormId,

        /// Idle editor ID.
        idle: IdleEditorId,
    },

    /// Make one actor look at another.
    LookAt {
        /// Actor looking.
        actor: FormId,

        /// Target looked at.
        target: FormId,
    },

    /// Stop an actor's look-at target.
    StopLook {
        /// Actor stopping its look.
        actor: FormId,
    },

    /// Assign a script package to one actor.
    AddScriptPackage {
        /// Actor receiving the package.
        actor: FormId,

        /// Script package form assigned to the actor.
        package: FormId,
    },

    /// Remove the current script package from one actor.
    RemoveScriptPackage {
        /// Actor losing the package.
        actor: FormId,
    },

    /// Reset an actor's AI/package selection.
    ResetAi {
        /// Actor reset.
        actor: FormId,
    },

    /// Add a note item to the player.
    AddNote {
        /// Note form added.
        note: FormId,
    },

    /// Award an achievement ID.
    AddAchievement {
        /// Achievement identifier.
        id: i32,
    },

    /// Activates one placed reference with an activating reference.
    Activate {
        /// Reference being activated.
        reference: FormId,

        /// Activating reference, usually the player.
        activator: FormId,
    },

    /// Hardcore mode changed.
    SetHardcore {
        /// New Hardcore state.
        enabled: bool,
    },
}
