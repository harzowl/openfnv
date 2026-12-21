//! misc

use super::super::{flag, prelude::*};
use super::PlayerControlBits;
use crate::state::ScriptAction;
use openfnv_core::Seconds;

/// Extracts the seven player-control flag fields from a command struct.
macro_rules! control_bits {
    ($fields:expr) => {
        PlayerControlBits {
            movement: $fields.movement,
            pipboy: $fields.pipboy,
            fighting: $fields.fighting,
            pov: $fields.pov,
            looking: $fields.looking,
            rollover: $fields.rollover,
            sneaking: $fields.sneaking,
        }
    };
}

/// Enables selected player control categories.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x060,
    name = "EnablePlayerControls",
    description = "Enables player controls.",
    docs = "https://geckwiki.com/index.php/EnablePlayerControls",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct EnablePlayerControls {
    /// Non-zero re-enables movement input.
    #[arg(integer, optional, default = 0)]
    movement: i32,

    /// Non-zero re-enables Pip-Boy access.
    #[arg(integer, optional, default = 0)]
    pipboy: i32,

    /// Non-zero re-enables fighting controls.
    #[arg(integer, optional, default = 0)]
    fighting: i32,

    /// Non-zero re-enables point-of-view switching.
    #[arg(integer, optional, default = 0)]
    pov: i32,

    /// Non-zero re-enables camera looking.
    #[arg(integer, optional, default = 0)]
    looking: i32,

    /// Non-zero re-enables rollover text.
    #[arg(integer, optional, default = 0)]
    rollover: i32,

    /// Non-zero re-enables sneaking.
    #[arg(integer, optional, default = 0)]
    sneaking: i32,
}

impl ExecuteCommand for EnablePlayerControls {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let bits = control_bits!(self);

        apply_controls(context, bits, false);

        Ok(0.0)
    }
}

/// Disables selected player control categories.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x061,
    name = "DisablePlayerControls",
    description = "Disables player controls.",
    docs = "https://geckwiki.com/index.php/DisablePlayerControls",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct DisablePlayerControls {
    /// Non-zero locks movement input.
    #[arg(integer, optional, default = 0)]
    movement: i32,

    /// Non-zero blocks Pip-Boy access.
    #[arg(integer, optional, default = 0)]
    pipboy: i32,

    /// Non-zero locks fighting controls.
    #[arg(integer, optional, default = 0)]
    fighting: i32,

    /// Non-zero blocks point-of-view switching.
    #[arg(integer, optional, default = 0)]
    pov: i32,

    /// Non-zero locks camera looking.
    #[arg(integer, optional, default = 0)]
    looking: i32,

    /// Non-zero blocks rollover text.
    #[arg(integer, optional, default = 0)]
    rollover: i32,

    /// Non-zero locks sneaking.
    #[arg(integer, optional, default = 0)]
    sneaking: i32,
}

impl ExecuteCommand for DisablePlayerControls {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        apply_controls(context, control_bits!(self), true);

        Ok(0.0)
    }
}

/// Applies non-zero control bits as enabled or disabled flags.
fn apply_controls(context: &mut CommandContext<'_>, bits: PlayerControlBits, disabled: bool) {
    let mut controls = context.host.player_controls();

    if bits.movement != 0 {
        controls.movement = disabled;
    }

    if bits.pipboy != 0 {
        controls.pipboy = disabled;
    }

    if bits.fighting != 0 {
        controls.fighting = disabled;
    }

    if bits.pov != 0 {
        controls.pov = disabled;
    }

    if bits.looking != 0 {
        controls.looking = disabled;
    }

    if bits.rollover != 0 {
        controls.rollover = disabled;
    }

    if bits.sneaking != 0 {
        controls.sneaking = disabled;
    }

    context.host.set_player_controls(controls);
}

/// Requests an autosave.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x15e,
    name = "Autosave",
    description = "Requests an autosave.",
    docs = "https://geckwiki.com/index.php/Autosave",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct Autosave {}

impl ExecuteCommand for Autosave {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::Autosave)?;

        Ok(0.0)
    }
}

/// Changes an actor's sex.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1e7,
    name = "SexChange",
    owner,
    description = "Changes the actor sex.",
    docs = "https://geckwiki.com/index.php/SexChange",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SexChange {
    /// Engine sex code: 0 male, 1 female, -1 toggle.
    #[arg(short)]
    sex: i32,

    /// Optional non-zero reset-head flag.
    #[arg(integer, optional, default = 0)]
    reset_head: i32,
}

impl ExecuteCommand for SexChange {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.reset_head;
        let male = self.sex == 0;
        context.host.sex_change(context.owner()?, male)?;

        Ok(0.0)
    }
}

/// Enables or disables Hardcore mode.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x24b,
    name = "SetHardcore",
    description = "Sets Hardcore mode.",
    docs = "https://geckwiki.com/index.php/SetHardcore",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetHardcore {
    /// Non-zero enables Hardcore mode.
    #[arg(integer)]
    enabled: i32,
}

impl ExecuteCommand for SetHardcore {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let enabled = self.enabled != 0;

        context.host.set_hardcore(enabled);
        context
            .host
            .push_action(ScriptAction::SetHardcore { enabled })?;

        Ok(0.0)
    }
}

/// Reports whether Hardcore mode is enabled.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x24a,
    name = "IsHardcore",
    description = "Returns whether Hardcore mode is enabled.",
    docs = "https://geckwiki.com/index.php/IsHardcore",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsHardcore {}

impl ExecuteCommand for IsHardcore {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_hardcore()))
    }
}

/// Requests opening movie playback; deferred to #530, so this returns at once.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x114,
    name = "PlayBink",
    description = "Requests Bink movie playback.",
    docs = "https://geckwiki.com/index.php/PlayBink",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct PlayBink {
    /// Video filename.
    #[arg(string)]
    name: String,

    /// Opaque playback option retained until movie playback exists.
    #[arg(integer, optional, default = 0)]
    first: i32,

    /// Secondary playback option retained for command parity.
    #[arg(integer, optional, default = 0)]
    second: i32,

    /// Tertiary playback option retained for command parity.
    #[arg(integer, optional, default = 0)]
    third: i32,

    /// Quaternary playback option retained for command parity.
    #[arg(integer, optional, default = 0)]
    fourth: i32,
}

impl ExecuteCommand for PlayBink {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.first, self.second, self.third, self.fourth);

        // TODO(#530): decode and play the opening Bink movie; skipped per #525.
        tracing::info!(movie = %self.name, "opening movie skipped (#530)");

        Ok(0.0)
    }
}

/// Pushes an image-space effect onto the active list.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x191,
    name = "ApplyImageSpaceModifier",
    alias = "imod",
    description = "Adds an imagespace modifier to the active list",
    docs = "https://geckwiki.com/index.php/ApplyImageSpaceModifier",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ApplyImageSpaceModifier {
    /// Image-space form pushed onto the effect list.
    #[arg(reference)]
    modifier: FormId,

    /// Optional duration in seconds.
    #[arg(number, optional, default = 0.0)]
    duration: f64,
}

impl ExecuteCommand for ApplyImageSpaceModifier {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let duration = (self.duration > 0.0).then_some(Seconds::new(self.duration as f32));
        context.host.apply_image_space(self.modifier, duration)?;

        Ok(0.0)
    }
}

/// Takes an image-space effect off the active list.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x192,
    name = "RemoveImageSpaceModifier",
    alias = "rimod",
    description = "Removes an imagespace modifier from the active list",
    docs = "https://geckwiki.com/index.php/RemoveImageSpaceModifier",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct RemoveImageSpaceModifier {
    /// Image-space form removed from the effect list.
    #[arg(reference)]
    modifier: FormId,

    /// Optional duration in seconds.
    #[arg(number, optional, default = 0.0)]
    duration: f64,
}

impl ExecuteCommand for RemoveImageSpaceModifier {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.duration;
        context.host.remove_image_space(self.modifier)?;

        Ok(0.0)
    }
}

/// Reports whether an image-space modifier is active.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x232,
    name = "IsImageSpaceActive",
    description = "Returns whether an image-space modifier is active.",
    docs = "https://geckwiki.com/index.php/IsImageSpaceActive",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsImageSpaceActive {
    /// Modifier form checked.
    #[arg(reference)]
    modifier: FormId,
}

impl ExecuteCommand for IsImageSpaceActive {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_image_space_active(self.modifier)))
    }
}

/// Requests music playback.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1ff,
    name = "PlayMusic",
    description = "Plays one music form.",
    docs = "https://geckwiki.com/index.php/PlayMusic",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct PlayMusic {
    /// Music form requested.
    #[arg(reference)]
    music: FormId,
}

impl ExecuteCommand for PlayMusic {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .push_action(ScriptAction::PlayMusic { music: self.music })?;

        Ok(0.0)
    }
}

/// No-op screen splatter trigger for the skipped cemetery stages.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x240,
    name = "TriggerScreenSplatter",
    alias = "tssp",
    description = "Trigger screen splatter",
    docs = "https://geckwiki.com/index.php/TriggerScreenSplatter",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct TriggerScreenSplatter {
    /// Splatter kind code.
    #[arg(integer)]
    kind: i32,

    /// First splatter coordinate passed through untouched.
    #[arg(number)]
    first: f64,

    /// Second splatter coordinate passed through untouched.
    #[arg(number)]
    second: f64,

    /// Third splatter coordinate passed through untouched.
    #[arg(number)]
    third: f64,
}

impl ExecuteCommand for TriggerScreenSplatter {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.kind, self.first, self.second, self.third, context);

        Ok(0.0)
    }
}

/// Sets the screen-splatter fade time and mode.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x243,
    name = "SetScreenSplatterFade",
    alias = "sspf",
    description = "Set screen splatter fade time",
    docs = "https://geckwiki.com/index.php/SetScreenSplatterFade",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetScreenSplatterFade {
    /// Fade duration in seconds retained for renderer parity.
    #[arg(number)]
    duration: f64,

    /// Fade mode flag retained for renderer parity.
    #[arg(integer)]
    mode: i32,
}

impl ExecuteCommand for SetScreenSplatterFade {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.duration, self.mode);

        Ok(0.0)
    }
}

/// Clears screen splatter.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x241,
    name = "ClearScreenSplatter",
    alias = "cssp",
    description = "Clear screen splatter",
    docs = "https://geckwiki.com/index.php/ClearScreenSplatter",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ClearScreenSplatter {}

impl ExecuteCommand for ClearScreenSplatter {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(0.0)
    }
}
