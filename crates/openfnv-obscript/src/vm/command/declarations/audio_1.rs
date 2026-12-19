//! Non-runnable `audio` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'SpeakSound' declaration for the audio subsystem. Play a spoken sound.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 308, name = "SpeakSound", description = "Play a spoken sound.", docs = "https://geckwiki.com/index.php?search=SpeakSound", owner, unimplemented, blocked = audio, parameters = [(0, 0, "Filename"), (1, 1, "Emotion"), (1, 1, "EmotionValue")])]
struct SpeakSound {}

/// Blocked 'PlaySound' declaration for the audio subsystem. Play a 2D sound. (Optional: 1 to indicate a system sound, 0 otherwise.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x026, name = "PlaySound", description = "Play a 2D sound. (Optional: 1 to indicate a system sound, 0 otherwise.", docs = "https://geckwiki.com/index.php/PlaySound", unimplemented, blocked = audio, parameters = [(12, 0, "Sound"), (1, 1, "Integer")])]
struct PlaySound {}

/// Blocked 'StreamMusic' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x04e, name = "StreamMusic", docs = "https://geckwiki.com/index.php/StreamMusic", unimplemented, blocked = audio, parameters = [(0, 0, "String")])]
struct StreamMusic {}

/// Blocked 'PlaySound3D' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b2, name = "PlaySound3D", docs = "https://geckwiki.com/index.php/PlaySound3D", unimplemented, blocked = audio, parameters = [(12, 0, "Sound")])]
struct PlaySound3D {}

/// Blocked 'PipboyRadio' declaration for the audio subsystem. Control the Pipboy radio. Enable, Disable, Tune
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a7, name = "PipboyRadio", alias = "prad", description = "Control the Pipboy radio. Enable, Disable, Tune", docs = "https://geckwiki.com/index.php/PipboyRadio", unimplemented, blocked = audio, parameters = [(0, 0, "String"), (4, 1, "ObjectReferenceID")])]
struct PipboyRadio {}

/// Blocked 'SetAudioMultithreading' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b0, name = "SetAudioMultithreading", alias = "SAM", docs = "https://geckwiki.com/index.php/SetAudioMultithreading", unimplemented, blocked = audio, parameters = [(1, 0, "Integer")])]
struct SetAudioMultithreading {}

/// Blocked 'SetNPCRadio' declaration for the audio subsystem. Enable/Disable NPC radio playback: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c4, name = "SetNPCRadio", alias = "snr", description = "Enable/Disable NPC radio playback: 0-Off, 1-On ", docs = "https://geckwiki.com/index.php/SetNPCRadio", unimplemented, blocked = audio, parameters = [(1, 0, "Integer"), (4, 0, "ObjectReferenceID")])]
struct SetNPCRadio {}

/// Blocked 'StartRadioConversation' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d6, name = "StartRadioConversation", docs = "https://geckwiki.com/index.php/StartRadioConversation", owner, unimplemented, blocked = audio, parameters = [(13, 1, "Topic")])]
struct StartRadioConversation {}

/// Blocked 'SetNoActivationSound' declaration for the audio subsystem. Set the sound to play when activation fails (Sound)
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1fc, name = "SetNoActivationSound", description = "Set the sound to play when activation fails (Sound)", docs = "https://geckwiki.com/index.php/SetNoActivationSound", unimplemented, blocked = audio, parameters = [(12, 0, "Sound")])]
struct SetNoActivationSound {}

/// Blocked 'ClearNoActivationSound' declaration for the audio subsystem. Clear the activation failure sound
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1fd, name = "ClearNoActivationSound", description = "Clear the activation failure sound", docs = "https://geckwiki.com/index.php/ClearNoActivationSound", unimplemented, blocked = audio)]
struct ClearNoActivationSound {}

/// Blocked 'PlayMusic' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ff, name = "PlayMusic", docs = "https://geckwiki.com/index.php/PlayMusic", unimplemented, blocked = audio, parameters = [(54, 0, "Music")])]
struct PlayMusic {}

/// Blocked 'PipBoyRadioOff' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x224, name = "PipBoyRadioOff", docs = "https://geckwiki.com/index.php/PipBoyRadioOff", unimplemented, blocked = audio)]
struct PipBoyRadioOff {}

/// Blocked 'FadeSFX' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x227, name = "FadeSFX", alias = "FSFX", docs = "https://geckwiki.com/index.php/FadeSFX", unimplemented, blocked = audio, parameters = [(2, 0, "Float")])]
struct FadeSFX {}

/// Blocked 'ForceRadioStationUpdate' declaration for the audio subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22c, name = "ForceRadioStationUpdate", alias = "FRSU", docs = "https://geckwiki.com/index.php/ForceRadioStationUpdate", unimplemented, blocked = audio)]
struct ForceRadioStationUpdate {}

/// Blocked 'SetRadioToDialogueOnlyMode' declaration for the audio subsystem. Set radio to dialogue only mode
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x278, name = "SetRadioToDialogueOnlyMode", description = "Set radio to dialogue only mode", docs = "https://geckwiki.com/index.php/SetRadioToDialogueOnlyMode", unimplemented, blocked = audio, parameters = [(1, 0, "Integer")])]
struct SetRadioToDialogueOnlyMode {}
