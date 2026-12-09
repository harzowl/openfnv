# Settings and localisation

Research ticket #171. An inventory of every configuration surface the original Fallout: New Vegas reads, in what order, and which subsystem consumes each group; then the localisation surface for the languages the game shipped in.

This page made no retail capture. `[documented]` means a public source states the fact; a community wiki is documentation of retail behaviour, not an oracle check. `[hypothesis]` marks anything still unverified. Where the original's bootstrap order is cited, the source is the local decompilation as recorded in [Runtime](runtime.md); that is a lead, not authority. No original asset or code is copied here.

## Source hierarchy for this page

- `[documented: GECK]` — GECK wiki pages on INI settings, settings, game settings, facial animation and the console.
- `[documented: Fallout Wiki]` — the public INI and BSA pages; a community compilation of retail files and behaviour.
- `[documented: fopdoc]` — the Fallout 3/New Vegas plugin format reference for the `GMST` record.
- `[documented: xEdit]` — the public xEdit 4.0 language-to-codepage table.
- `[documented: Bethesda]` — Bethesda support and store pages for the shipped language sets.
- `[documented: PCGamingWiki]` — install layout, localisation distribution and `.nam` behaviour.
- `[documented: community report]` — a public first-hand account of retail behaviour; secondary, and not an oracle check.
- Community sources are tagged by subject (`community, subtitles`, `community font patches`, `community localisation packages`, ...) and listed under Sources.
- `[decomp lead]` — a behaviour lead from the local decompilation, as recorded in `runtime.md`.
- `[hypothesis]` — unconfirmed; needs a retail check.

## 1. What the original reads

### 1.1 Files and their owners

| Artifact | Location (virtual) | Written by | Read by | Role |
| --- | --- | --- | --- | --- |
| `Fallout_default.ini` | game root | installer | launcher only | Template for a new user `Fallout.ini`; also the source for the launcher's "Default" button. |
| `low.ini`, `medium.ini`, `high.ini`, `very_high.ini` | game root | installer | launcher only | Graphics-quality presets. Applying a preset copies their values into the user INIs. |
| `Fallout.ini` | `%USERPROFILE%\Documents\My Games\FalloutNV\` | launcher on first run, then user or tools | engine | Engine settings: bootstrap, streaming, rendering, physics, AI, UI, audio, gameplay, debug. |
| `FalloutPrefs.ini` | same folder | launcher and in-game Options menu | engine | Player-facing preferences: display device and resolution, audio volumes, key bindings, subtitles, difficulty, launcher state. |
| `FalloutCustom.ini` | same folder | user, or a mod | engine, conditionally | Override layer. GECK documentation attributes it to JIP LN NVSE; the retail engine's own read order also reports a custom INI. Native support is unconfirmed. |
| `GECKCustom.ini`, `GECKPrefs.ini` | same folder | GECK | GECK only | Editor configuration. Not a runtime settings source. |
| `plugins.txt` | `%LOCALAPPDATA%\FalloutNV\` | launcher and mod managers | engine | The active-plugin set. |
| `*.nam` | `Data\` next to a plugin | installer | engine | Force-load marker for a plugin. |
| Registry `Installed Path` | `HKLM\SOFTWARE\Bethesda Softworks\FalloutNV` (32-bit view; `Wow6432Node` on 64-bit) | installer | launcher, external tools | Install location. Not a gameplay setting. |
| `GMST` records | inside plugins | GECK or a plugin | engine | Game settings and the string labels for the interface. |
| `FalloutNV.exe` | game root | build | engine | Built-in defaults for settings the INIs and the ESM do not supply, including the English `s*` game settings. |
| `Data\Strings\*.STRINGS`, `.DLSTRINGS`, `.ILSTRINGS` | `Data\Strings\` | plugin author | engine | Localised string tables for a plugin whose localized flag is set. Format owned by [the ESM container page](../formats/esm-container.md#localized-strings). |

Sources: `[documented: Fallout Wiki, Fallout.ini]` for the two user INIs, the template and the preset files; `[documented: PCGamingWiki]` for the configuration location, `plugins.txt`, `.nam` and the Epic variant; `[documented: GECK, INI Settings]` for the launcher generating the user INIs and for `FalloutCustom.ini`; `[documented: GECK, Complete List of GameSettings]` for the executable's built-in settings.

`bUseMyGamesDirectory` in `[General]` selects the My Games layout; `SLocalSavePath=Saves\` and `SLocalMasterPath=Data\` then locate saves and masters. `[hypothesis]` The default is 1 on PC and the key is how a portable install switches to the game-directory layout.

### 1.2 Precedence

The engine's value chain, lowest to highest:

1. Built-in defaults compiled into `FalloutNV.exe`. A missing key is not an error; the engine uses its own value. String settings with no value stay empty rather than reverting to a default. `[documented: Fallout Wiki, Fallout.ini]`
2. `Fallout.ini` in the user folder.
3. `FalloutPrefs.ini` in the user folder. For a key present in both files, the prefs value wins. Two documented exceptions: `iPresentInterval` uses the `Fallout.ini` value, and `iRadialBlurLevel` may do the same. `[documented: Fallout Wiki, Fallout.ini]`
4. A runtime `SetINISetting` call or a console `SetINI`. Session only; nothing is written back. `[documented: GECK, SetINISetting; Fallout Wiki, console commands]`
5. `SetGameSetting` / `setgs` for a GMST, also session only. `[documented: Fallout Wiki, console commands]`

The shipped template and the quality presets sit outside this chain. The launcher reads them and writes the user INIs; the engine reads the user INIs. Editing the template changes what the next generated profile or the launcher's Default button produces, not the current profile. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` The engine never reads `Fallout_default.ini` or the preset INIs directly; the launcher always materialises their values first.

The bootstrap order reported by the local decompilation is registry, game INI, a second settings collection, the renderer collection, then a custom INI. `[decomp lead: runtime.md, Bootstrap]` Mapping those names onto the files above gives registry → `Fallout.ini` → `FalloutPrefs.ini` → renderer/device values → `FalloutCustom.ini`. `[hypothesis]`

The launcher rewrites parts of the user INIs when it runs: display detection writes `sD3DDevice`, the adapter, the device identifier parts and the resolution; the Options menu writes prefs. Community documentation reports that `Fallout.ini` can be overwritten by Steam or the launcher at start-up, and recommends making the file read-only or using a custom INI. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` Which launch paths rewrite which file is not settled.

Steam Cloud can carry a `falloutprefs.ini` in the app's remote storage in addition to saves, so a cloud restore can beat a local edit. `[documented: community report]` `[hypothesis]` The current retail client still does this; early reports say cloud prefs were disabled after a save bug.

### 1.3 Parsing rules

These rules decide whether a migrated value is read the same way as the original.

- The file is line based. A section starts with `[name]`; a value is `key=value`; `;` starts a comment that runs to end of line, including after a value. `[documented: Fallout Wiki, Fallout.ini]`
- Only the first section with a given name is read; a later duplicate section is ignored. `[documented: Fallout Wiki, Fallout.ini]`
- Duplicate keys inside one section are not specified. The reported guess is that the first wins. `[hypothesis]`
- Deleting a key falls back to the engine default. Deleting a string value leaves it empty. `[documented: Fallout Wiki, Fallout.ini]`
- The leading letter is a convention, not a parser rule: `b` boolean, `i` integer, `u` unsigned, `f` float, `r` colour (`r,g,b` or `r,g,b,a`, 0–255 components), `s`/`S` string. The consumer asks for a type; `GetINISetting` returns the text. `[documented: Fallout Wiki, Fallout.ini]`
- Floats are written with four decimals by `SaveIniFiles` and printed with two by `GetINISetting`. The engine parses more precision than it prints. Large values written with four decimals are reported to misparse in rare cases. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` The failure mode and threshold.
- Lookup case sensitivity is undocumented. The wiki shows the key as `SLanguage` while the shipped template writes `sLanguage`. Treat lookup as case-insensitive and preserve the original spelling on write. `[hypothesis]`
- Text encoding of the INI is not declared. All shipped keys and values that matter are ASCII. `[hypothesis]` The reader uses the system ANSI code page, so a comment or a path with non-ASCII bytes may decode differently per machine.

### 1.4 Preferences override set

About 120 keys live in `FalloutPrefs.ini`, in 14 sections plus `[General]`. The set below is the portable part; the device block is per machine.

| Section | Keys | What the game takes from prefs |
| --- | --- | --- |
| `[Audio]` | 6 | Master, music, effects, voice, radio and foot volume. |
| `[BlurShader]`, `[BlurShaderHDR]` | 2 | Blur and HDR toggles. |
| `[Controls]` | ~33 | Mouse sensitivity, invert-Y, gamepad rumble and every key binding, stored as a device/scan-code value. |
| `[Decals]` | 1 | `uMaxDecals`. |
| `[Display]` | ~27 | Device name, adapter, resolution, fullscreen, VSync, MSAA, anisotropy, shadow mode and resolution, gamma, LOD fades, screenshots, Eyefinity. |
| `[GamePlay]` | 13 | Crosshair, both subtitle toggles, difficulty, kill camera, autosave triggers, quest markers, iron sights, redeemed content. |
| `[Grass]`, `[Imagespace]`, `[Interface]`, `[LOD]`, `[TerrainManager]`, `[Water]` | ~25 | Quality-dependent rendering values, HUD/Pip-Boy colours, radial blur. |
| `[Launcher]` | 3 | `bEnableFileSelection`, `bShowAllResolutions`, `uLastAspectRatio`. Launcher UI only. |
| `[General]` | 1 | `sLanguage`. |

Sources: `[documented: Fallout Wiki, Fallout.ini]` for the override list and the defaults table; `[documented: Step Modifications, default values]` for the prefs section layout. `[hypothesis]` The exact binding encoding and the meaning of `uiRedeemedContent`.

`iPresentInterval` is the notable inversion: the engine uses the `Fallout.ini` value even when prefs also has one. `iRadialBlurLevel` may behave the same. `[documented: Fallout Wiki, Fallout.ini]`

### 1.5 Launcher behaviour that shapes the files

- On first run the launcher creates `Documents\My Games\FalloutNV`, writes `Fallout.ini` and `FalloutPrefs.ini`, detects the GPU and fills the display block. `[documented: Fallout Wiki, Fallout.ini]`
- If `sD3DDevice` is present, the launcher does not re-run device detection. That makes `sD3DDevice` the switch between "launcher detects" and "player chose". `[documented: Step Modifications]`
- The quality buttons (Low/Medium/High/Ultra/Default) read the matching preset INI and apply its values. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` Which preset maps to "Ultra" (`very_high.ini`) and whether it rewrites prefs as well as `Fallout.ini`.
- `bEnableFileSelection` shows the Data Files button; `bShowAllResolutions` and `uLastAspectRatio` are launcher UI state. None affect the running game. `[documented: Step Modifications]` `[hypothesis]` The game ignores `[Launcher]` entirely.
- The launcher is localised separately from the game. Its language can disagree with `sLanguage`, and that is not a bug in the settings model. `[documented: community report]` `[hypothesis]` The launcher reads the Steam language directly.

### 1.6 Plugin activation, `plugins.txt`, `.nam` and DLC

Plugin selection is a second settings surface, separate from the INIs but stored in the same user profile.

- `plugins.txt` holds the active plugin names, one per line, in `%LOCALAPPDATA%\FalloutNV\`. A line is a bare filename; the `*` prefix is the Fallout 4 convention and is not part of the New Vegas format. `[documented: PCGamingWiki; LOOT, load orders]`
- In Fallout 3 and New Vegas, the file lists which plugins are active; the load order itself comes from the plugin files' timestamps, with masters before non-masters. `[documented: LOOT, load orders]` Mod managers rewrite timestamps or use a `loadorder.txt` of their own; that file is not an original game input.
- `STestFile1` through `STestFile10` in `[General]` force up to ten plugin names into the load. The shipped template sets `STestFile1=FalloutNV.esm`; the rest are empty. `[documented: GECK, INI Settings; Fallout Wiki, Fallout.ini]` The engine enables these before it reads `plugins.txt`. `[decomp lead: runtime.md, Bootstrap]`
- A `.nam` file beside a plugin force-loads it regardless of the tick state in Data Files. That is why the shipped DLC cannot be unticked while its `.nam` exists. `[documented: PCGamingWiki]`
- `bEnableFileSelection=1` in `[Launcher]` exposes the tick list in the launcher; it does not change the engine's rules. `[documented: Step Modifications]`
- `sEssentialFileCacheList` and `sUnessentialFileCacheList` are archive/file preload lists, not plugin activation. They name archives and media to keep cached. The shipped New Vegas template still contains Fallout 3-era names such as `Fallout.esm`; do not read the cache list as an authoritative archive list. `[documented: GECK, INI Settings; Fallout Wiki, Fallout.ini]`
- `[Archive] SArchiveList` names the base-game archives. `bUseArchives`, `bInvalidateOlderFiles` and `SInvalidationFile` decide whether a loose file supersedes an archive entry. Archive precedence itself belongs to [BSA paths](../formats/bsa-paths.md). `[documented: Fallout Wiki, Fallout.ini]`

The DLC masters are `DeadMoney.esm`, `HonestHearts.esm`, `OldWorldBlues.esm`, `LonesomeRoad.esm`, `GunRunnersArsenal.esm`, and the four Courier's Stash packs `CaravanPack.esm`, `ClassicPack.esm`, `MercenaryPack.esm`, `TribalPack.esm`. Each ships a `.nam` and, in a localised install, a `_lang.esp`. `[documented: Fallout Wiki, BSA file; PCGamingWiki]`

There is no per-DLC INI section. DLC behaviour is carried by the DLC plugin's records and GMSTs, plus the plugin's archives. `[documented: Fallout Wiki, BSA file]`

A language plugin is conventionally placed directly after the master it translates: it must load after that master, and loading before mods stops it overriding their records. `.nam` and `STestFileN` force the plugin to load but do not by themselves fix its position; a manager that appends it last makes it win over mods. `[hypothesis]` `[documented: community localisation packages]`

### 1.7 Registry

The install location is the only registry value with a documented settings role. `HKLM\SOFTWARE\Bethesda Softworks\FalloutNV\Installed Path` is a string value holding the game root with a trailing backslash; on 64-bit Windows a 32-bit installer writes it under the `Wow6432Node` view of the same path. `[documented: PCGamingWiki; community report]`

- The launcher reads it to find the executable and `Data\`. A missing or stale value makes the launcher offer to install the game instead of play. `[documented: PCGamingWiki]`
- External tools that patch the executable or read the data directory use the same value. `[documented: community report]`
- The running game most likely inherits its working directory from the launcher and does not read the key itself. `[hypothesis]`
- No `HKEY_CURRENT_USER` gameplay settings are documented. Language is `sLanguage`; display and audio are INIs. Installer and uninstaller keys are operating-system bookkeeping, not game settings.
- Migration reads the value for discovery and never writes it. A Linux or Proton install supplies the path explicitly.

### 1.8 Game settings (GMST) and their defaults

A `GMST` is a form, not an INI key. Its record is `EDID` plus `DATA`; `DATA` is a null-terminated string when the editor ID starts with `s`, a 32-bit float when it starts with `f`, and a 32-bit integer otherwise. `[documented: fopdoc, GMST]` The integer form carries the `b` (boolean), `i` (signed), `u` (unsigned) and `r` (colour) conventions.

Defaults come from three places:

1. The engine's built-in table. GECK documents a complete list of Fallout: New Vegas game settings with default values that is visible in Gameplay → Settings without loading an ESM, and states that settings whose names start with `s` are hard-coded strings in the game executable. `[documented: GECK, Complete List of GameSettings]`
2. `GMST` records in the base ESM and in plugins. The general record rule is that the last loaded plugin wins. `[documented: Fallout Wiki, Form ID]` For a `GMST` added under a new FormID, lookup is reported to be by editor ID, which is how translation plugins add missing interface strings. `[hypothesis]`
3. A session override from `setgs` / `SetGameSetting`. It resets on exit. `[documented: Fallout Wiki, console commands]`

The English `FalloutNV.esm` is reported to contain only a small part of the full set, with the rest supplied by the executable; localised ESMs ship the translated string settings as records. `[hypothesis]` The reported split is 129 of about 1,445 settings. If that holds, a parity engine cannot build its GMST table from the ESM alone.

Representative settings with a documented default:

| GMST | Type | Default | Consumer |
| --- | --- | --- | --- |
| `fMoveRunMult` | float | 4 | Actor movement. `[documented: Fallout Wiki, console commands]` |
| `fHCStarvationRate` | float | 25 | Hardcore needs. `[documented: community, hardcore rates]` |
| `fHCDehydrationRate` | float | 10 | Hardcore needs. `[documented: community, hardcore rates]` |
| `fHCSleepDeprivationRate` | float | 50 | Hardcore needs. `[documented: community, hardcore rates]` |
| `sGeneralSubtitles`, `sDialogueSubtitles` | string | menu labels | Interface labels; not the on/off switch. `[documented: community, subtitles]` |

The on/off subtitle state is not a GMST. It is `bGeneralSubtitles` and `bDialogueSubtitles` in `[GamePlay]` of the prefs file. The `s*` settings with similar names are only the labels in the Options menu. `[documented: community, subtitles]` `[hypothesis]` That the game never reads those two string settings for behaviour.

Precedence for a value used by the game is therefore: engine default, then the winning `GMST` record by load order, then a session `setgs`. INI keys and GMSTs are separate namespaces; a key and a setting with the same name are not guaranteed to share storage. `[hypothesis]` Every such collision, such as `fGlobalTimeMultiplier`, needs an oracle check.

## 2. Fallout.ini inventory

The shipped template has 44 sections and about 720 keys, counted from a public copy of the file. The engine also recognises sections and keys that are absent from the template, mostly debug and test knobs; one community dump lists 51 sections and about 810 recognised keys. `[documented: Fallout Wiki, Fallout.ini; Step Modifications, default values]` The count is not a contract; the loader must accept unknown sections and keys and keep them.

In the tables, "—" means the section is absent from the shipped template but is still read by the engine.

The inventory below groups every section by the subsystem that consumes it. Class A means the value is observable and parity depends on it. Class B means it steers loading, paths or startup and must be honoured even if the effect is indirect. Class C means store and round-trip, but no runtime consumer is known; debug and editor knobs live here.

The page lists every section, and every setting that has a documented consumer or a parity hazard. The remaining keys are enumerated by the data audit from the player's files rather than transcribed here: one home for the values, and no drift between a table and the real template.

### 2.1 Bootstrap, paths and archives

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[General]` | 88 | A/B | Engine bootstrap. Force-load list (`STestFile1..10`), start cell and world, `sLanguage`, save and master paths, My Games switch, threading, grid and buffer sizes, FaceGen, LOD and texture distances, `iFPSClamp`, `fGlobalTimeMultiplier`, `bAlwaysActive`, `bBorderRegionsEnabled`, archive cache lists. |
| `[Archive]` | 8 | B | `SArchiveList`, `bUseArchives`, `bInvalidateOlderFiles`, `SInvalidationFile`, retention flags. |
| `[BackgroundLoad]` | 24 | B | Background cell load, lip load, pathing, model cloning. `bBackgroundLoadLipFiles=0`. |
| `[MESSAGES]` | 7 | C | Message boxes and logging: `bAllowYesToAll`, `bBlockMessageBoxes`, `iFileLogging`. |
| `[GeneralWarnings]` | 2 | C | Master-mismatch warning text. Localisable in principle; shipped English. |
| `[CopyProtectionStrings]` | 4 | C | Disc-protection messages. Steam/GOG do not use the path. `[hypothesis]` |
| `[Online]` | — | C | `bXenonLoadDownloadedContent`, `uXenonPresenceUpdateInterval`; console-era online settings. `[hypothesis]` Inert on PC. |
| `[SaveGame]` | — | A | Backup count, scripted autosave/force-save, save screenshot, missing-content dialogue. Some keys also appear in `[General]`. |

Notable values: `STestFile1=FalloutNV.esm`, `sLanguage=ENGLISH`, `SLocalSavePath=Saves\`, `SLocalMasterPath=Data\`, `uGridsToLoad=5`, `uGridDistantCount=20`, `iFPSClamp=0`, `fGlobalTimeMultiplier=1.0000`. `iNumHWThreads` and `bAlwaysActive` are absent from the template; the GECK default for the former is 2 and for the latter 1, while a community dump shows 4 for threads, probably machine-derived. `[documented: Fallout Wiki, Fallout.ini; GECK, INI Settings; Step Modifications]` `[hypothesis]` The thread value is recalculated by the launcher.

### 2.2 Display and rendering

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[Display]` | 96 | A | Window and device: `iSize W/H`, `bFull Screen`, `sD3DDevice`, `iAdapter`, `uVideoDeviceIdentifierPart1..4`, `iPresentInterval`, `iMultiSample`, `iMaxAnisotropy`, shadow mode/resolution, gamma, FOV, decals per frame, screenshots. |
| `[LOD]` | 56 | A | Object, item, actor and tree LOD distances and fade multipliers. |
| `[DistantLOD]` | 3 | A | Distant LOD build and display. |
| `[TerrainManager]` | 11 | A | Block and tree load distances, terrain split multiplier. |
| `[Landscape]` | 12 | A | Default land textures, texture tiling, land border colours. |
| `[Water]` | 20 | A | Water shader, reflections, refractions, depth, displacement, surface texture and resolution. |
| `[Weather]` | 7 | A | Precipitation, sun size and glare, colour remap values. |
| `[Imagespace]` | — | A | Motion blur, radial blur, depth of field, depth range. |
| `[BlurShader]`, `[BlurShaderHDR]`, `[BlurShaderHDRInterior]`, `[GethitShader]`, `[ScreenSplatter]` | 41 | A | Full-screen post effects. |
| `[Decals]` | 3 | A | `uMaxDecals` and per-frame counts. |
| `[Grass]` | 13 | A | Grass density, fade distances, wind. |
| `[SpeedTree]` | 14 | A | Tree LOD, wind and leaf fade. |
| `[bLightAttenuation]` | 12 | A | Constant/linear/quadratic light attenuation. |
| `[Absorb]` | 12 | A | Absorb-effect visuals. |

The display block is duplicated in prefs; prefs wins, except `iPresentInterval`. `sD3DDevice` is the launcher's detection switch, not an engine renderer choice. `[documented: Step Modifications]`

### 2.3 Audio and voice

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[Audio]` | 52 | A | Master/music/effects/voice/radio/foot volumes, attenuation filters, dialogue min/max distance, radio update interval, collision sound thresholds, decode buffer size. |
| `[Voice]` | 4 | A | File extensions for spoken dialogue and lip sync: `SFileTypeGame=ogg`, `SFileTypeLip=lip`, `SFileTypeLTF=ltf`, `SFileTypeSource=wav`. |
| `[MAIN]` | 6 | A | Voice attenuation for weapons, low-performance voice distance, controller mouse scaling, quest-script delay, default interface atlas. |
| `[Loading]` | 14 | A/B | Loading and main-menu background intervals, screen counts, welcome screens, initial sound, title music. |

The effective voice volume and the subtitle toggles are prefs values, not INI values. `[documented: Fallout Wiki, Fallout.ini]`

### 2.4 Gameplay

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[GamePlay]` | 10 | A | Health bar, challenge updates, demigod mode, detection picks, dismemberment per frame, progress tracking. |
| `[MAIN]` | 6 | A | Combat voice distances, weapon interior attenuation, VATS-adjacent camera values. |
| `[Combat]` | — | A/C | Large block of combat tuning and debug toggles; absent from the template. |
| `[VATS]` | 8 | A | VATS camera, blur, scanline, light and colour values. |
| `[Hacking]` | 5 | A | Minimum skill per terminal difficulty. |
| `[Pipboy]` | 5 | A | Pip-Boy flicker, blur, scanline, scroll knob. |
| `[RenderedTerminal]` | 16 | A | Terminal render camera, scanlines, screen light, face/race menu framing. |
| `[RenderedMenus]` | — | A | Rendered-menu toggle. |
| `[InterfaceFX]` | 22 | A | Menu/HUD blur, scanlines, bursts, shudder, pulse, screen light, scanline texture. |
| `[Surgery3D]` | — | A | Face/surgery menu camera and framing. `[hypothesis]` |
| `[CameraPath]` | 4 | C | Camera-path recording tool: take, directory, FPS, NIF. |
| `[Loading]` | 14 | A | Loading-screen selection. |

### 2.5 Interface and input

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[Interface]` | 48 | A | Picking radii and method, console availability, key repeat, menu blur and background opacity, HUD shake, safe zones, interface tint, dialogue camera. |
| `[Menu]` | 8 | A | Console font slot, size and position, debug text font and colour, credits speed. |
| `[Controls]` | 7 | A | Mouse acceleration and sensitivity, gamepad look speeds. Bindings live in prefs. |
| `[Fonts]` | 9 | A | Font file per UI slot. |

`bAllowConsole=1` is `[Interface]`; the console's font is `iConsoleFont=2` and debug text is `iDebugTextFont=3`, both indexing the `[Fonts]` slots. `[documented: Fallout Wiki, Fallout.ini]` This is the link between localisation and the debug overlay: replacing a font changes both.

### 2.6 Simulation, animation and AI

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[HAVOK]` | 24 | A | Timestep, substeps, solver, threads, contact points, pick times, character controller warp distance, ragdoll/world flags. |
| `[RagdollAnim]`, `[RagdollFeedback]` | 14 | A | Ragdoll animation and feedback. |
| `[FootIK]`, `[LookIK]`, `[GrabIK]`, `[HeadTracking]` | 14 | A | Inverse kinematics and head tracking. |
| `[Pathfinding]`, `[Pathing]` | 11 | A | Path smoothing, avoidance, door cutting, turn speeds, debug draw. |
| `[NavMeshGeneration]` | — | C | Editor/navmesh generation. |
| `[AnimationWarning]` | — | C | Animation warning thresholds. |
| `[BudgetCaps]` | — | C | Frame budget caps. |

### 2.7 Debug and test

| Section | Template keys | Class | Consumers and notes |
| --- | --- | --- | --- |
| `[Debug]` | 3 | C | `bDebugFaceGenCriticalSection`, `bDebugFaceGenMultithreading`, `bDebugSaveBuffer`. Documented as possibly unused. |
| `[TestAllCells]` | 8 | C | Asset audit mode: show textures/icons, skip checks, test load, messages, unused objects. |
| Debug keys elsewhere | — | C | `bHavokDebug`, `bDisplayBoundingVolumes`, `bShowCheckMemoryOutput`, `bRunVTuneTest`, `bCreate Maps Enable`, `bWarnOnMissingFileEntry`, `bQueueWarnings`, `bDebugSpectatorThreats`, the `bDebugCombat*` and `bProjectileDebug` family, `bVATSSmartCameraCheckDebug`, `bCreateDebugInfo`, `bDrawPathBounds`, `iDebugTextTopBottomOffset`, `rDebugTextColor`. |

`[TestAllCells]` and `bCreate Maps Enable` are development tools, not player settings. They should be accepted and stored, and must not silently enable themselves. `[documented: Fallout Wiki, Fallout.ini]`

### 2.8 Section roster

The template's 44 sections, with template key counts:

`[General]` 88, `[Display]` 96, `[Controls]` 7, `[Water]` 20, `[Audio]` 52, `[Pathfinding]` 11, `[MAIN]` 6, `[HAVOK]` 24, `[RagdollAnim]` 14, `[FootIK]` 12, `[LookIK]` 2, `[Interface]` 48, `[Loading]` 14, `[Menu]` 8, `[GamePlay]` 10, `[Fonts]` 9, `[SpeedTree]` 14, `[Debug]` 3, `[BackgroundLoad]` 24, `[LOD]` 56, `[Weather]` 7, `[Voice]` 4, `[Grass]` 13, `[Landscape]` 12, `[bLightAttenuation]` 12, `[BlurShaderHDRInterior]` 8, `[BlurShaderHDR]` 17, `[BlurShader]` 12, `[GethitShader]` 3, `[MESSAGES]` 7, `[DistantLOD]` 3, `[GeneralWarnings]` 2, `[Archive]` 8, `[CameraPath]` 4, `[Absorb]` 12, `[TestAllCells]` 8, `[CopyProtectionStrings]` 4, `[Pipboy]` 5, `[InterfaceFX]` 22, `[RenderedTerminal]` 16, `[Decals]` 3, `[TerrainManager]` 11, `[VATS]` 8, `[ScreenSplatter]` 1.

Sections the engine recognises but the template omits include `[Combat]`, `[GrabIK]`, `[HeadTracking]`, `[Imagespace]`, `[NavMeshGeneration]`, `[Online]`, `[Pathing]`, `[RagdollFeedback]`, `[RenderedMenus]`, `[SaveGame]` and `[Surgery3D]`. `[documented: Step Modifications, default values; Fallout Wiki, Fallout.ini]`

## 3. Localisation surface

### 3.1 Shipped languages

Bethesda support lists English, French, German, Italian and Spanish as the supported languages of the international release. `[documented: Bethesda support]` The Eastern-European Steam product (`EN/PL/CZ/RU`) adds Polish, Czech and Russian. `[documented: EN/PL/CZ/RU product listing]` Czech is documented as an official base-game language on retail, GOG and Steam. `[documented: PCGamingWiki]` The Japanese release is a console release with a Japanese dub. `[documented: Japanese release announcement; GameFAQs release data]` There is no official Japanese PC release; the PC Japanese patches are fan work. `[documented: PCGamingWiki]`

| Language | `sLanguage` token | Release | UI | Voice | Subtitles | Font coverage |
| --- | --- | --- | --- | --- | --- | --- |
| English | `ENGLISH` | all PC releases | yes | yes | yes | Western European |
| French | `FRENCH` | international | yes | yes | yes | Western European |
| German | `GERMAN` | international | yes | yes | yes | Western European |
| Italian | `ITALIAN` | international | yes | yes | yes | Western European |
| Spanish | `SPANISH` | international | yes | yes | yes | Western European |
| Czech | `CZECH` | EN/PL/CZ/RU, GOG, retail | yes | no | yes | Central European |
| Polish | `POLISH` | EN/PL/CZ/RU, retail | yes | no | yes | Central European |
| Russian | `RUSSIAN` | EN/PL/CZ/RU, retail | yes | yes | yes | Cyrillic |
| Japanese | `JAPANESE` | console only | yes | yes | yes | Japanese |

Sources and confidence:

- UI, voice and subtitle availability for English, French, German, Italian and Spanish: the international release ships localised voice archives. A public guide swaps `Fallout - Voices1.bsa` between Steam languages to combine foreign subtitles with English audio, which confirms per-language voice archives. `[documented: Steam community guide]`
- Russian voice is reported as a full dub in the 1C release; text-only packages also exist. `[documented: community report]` `[hypothesis]` The dub covers the base game and DLC.
- Czech and Polish voice: no voice archive replacement is documented; the localisations are text and subtitles. `[hypothesis]`
- Japanese voice: the console release announced a Japanese voice cast. `[documented: Japanese release announcement]`
- `sLanguage` spellings are observed values, not a documented enum. `[documented: Fallout Wiki, Fallout.ini; community report]` `[hypothesis]` The engine accepts exactly these upper-case tokens, matches them case-insensitively, and falls back to English on an unknown token.

Only the eight PC languages are in scope for parity. Chinese, Hungarian, Portuguese, Turkish and Ukrainian exist only as fan translations and are out of scope. `[documented: PCGamingWiki]`

### 3.2 How text is stored

Fallout: New Vegas base content does not use the localized-plugin string-table path: string subrecords hold inline bytes. `[documented: the ESM container page](../formats/esm-container.md#localized-strings)` The container format still supports the localized flag and the three string tables, and a plugin may use them; the engine must detect and resolve or reject that path. `[documented: ReverseEngineering.wiki, string tables]`

A shipped non-English install uses one of two patterns, and some installs use both:

- **Translated master.** `FalloutNV.esm` and each DLC ESM carry translated inline strings. A small `_lang.esp` may still exist for interface and system strings that live outside the ESM. Known for Russian 1C installs and for community translated masters. `[documented: community localisation packages]` `[hypothesis]` French, German, Italian and Spanish use this pattern.
- **Language plugin.** English masters stay in place and `FalloutNV_lang.esp`, `DeadMoney_lang.esp`, `HonestHearts_lang.esp`, `OldWorldBlues_lang.esp`, `LonesomeRoad_lang.esp`, `GunRunnersArsenal_lang.esp` and the four pack `_lang.esp` files override records with translated strings. Known for Polish and for some Russian installs. `[documented: PCGamingWiki; community localisation packages]`

The language plugin explains several observations:

- It is a normal plugin and follows load order, so it can override a later mod's records and conflict with patches. `[documented: PCGamingWiki]`
- It is force-loaded like the DLC, so unticking it in Data Files does not remove it while its `.nam` exists. `[documented: PCGamingWiki]` `[hypothesis]` Localised installs ship a `.nam` for each `_lang.esp`; removing both is the working disable path.
- A language plugin can be reduced to only the records that set the main-menu and system-message strings, which shows that those strings are not all in the ESM. `[documented: community report]` `[hypothesis]` They are read from the executable or the interface files by name.
- A localised template may name the language plugin in `STestFile2` or `STestFile3`. The slot is not fixed; what matters is that the plugin is in the force-load list. `[documented: GECK, INI Settings; community report]` `[hypothesis]` Retail localised templates use one of those two slots.

Interface text lives in more than one place: GMST string settings (labels), scaleform/interface files, and textures with baked-in words. `[hypothesis]` Which main-menu labels are GMSTs, which are in the interface files, and which are baked into textures is unresolved. This is the largest localisation unknown for parity.

### 3.3 Encodings

String bytes carry no encoding marker, in an ESM subrecord or in a `.STRINGS` file. xEdit chooses a code page from the language suffix in the string-table name, and allows a `.cpoverride` file per plugin. Its public 4.0 table is:

| Language | Code page |
| --- | --- |
| English, French, German, Italian, Spanish | 1252 (Windows Latin-1) |
| Czech, Polish | 1250 (Windows Central European) |
| Russian | 1251 (Windows Cyrillic) |
| Japanese | UTF-8 in xEdit 4; historically 932 |

`[documented: xEdit 4.0 release notes]` The table is a tooling convention, not an engine statement. `[hypothesis]` The original engine decodes inline plugin text with the same per-language ANSI code page, and a mismatched code page produces the reported "hieroglyphs" when Russian text meets a font or decode path that expects 1252.

For OpenFNV: decode at the file boundary into UTF-8, choose the code page from the resolved language, and keep the original bytes for any string that fails to decode so it can be written back unchanged. The code-page choice must be configurable per plugin, because a mod can be localised into a language different from `sLanguage`.

### 3.4 Fonts

`[Fonts]` has nine slots: `sFontFile_1` through `sFontFile_9`. The shipped values name `.fnt` files under `Textures\Fonts\`: `Glow_Monofonto_Large`, `Monofonto_Large`, `Glow_Monofonto_Medium`, `Monofonto_VeryLarge02_Dialogs2`, `Fixedsys_Comp_uniform_width`, `Glow_Monofonto_VL_dialogs`, `Baked-in_Monofonto_Large`, `Glow_Futura_Caps_Large` and `NVFont_Test`. `[documented: Fallout Wiki, Fallout.ini]`

A `.fnt` is a bitmap font: a glyph atlas texture plus metrics. Glyph coverage is fixed by the file, so a font that covers Western European accents cannot render Cyrillic. The PCR build ships Cyrillic-capable fonts; the international/Ultimate ROW build is reported to remove them, which is why a Russian text mod on a ROW install produces unreadable glyphs. `[documented: community report]` `[hypothesis]` The ROW font set lacks Cyrillic while the PCR set includes it. Patch mods that add accented or Cyrillic glyphs exist precisely because coverage is per file. `[documented: community font patches]`

Consumers: slots 4 and 6 are named for dialogue; the console uses slot 2 and debug text uses slot 3 (`iConsoleFont=2`, `iDebugTextFont=3` in `[Menu]`). `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` The mapping of slots 1 and 7 to specific HUD elements.

Resources are read from the player's install; OpenFNV ships no font asset. Missing glyphs must produce a recorded fallback and a diagnostic, never a silent substitution of a different typeface.

### 3.5 Voice and lip sync

- Voice clips live at `Data\Sound\Voice\<plugin filename>\<voice type>\<response file>.<ext>`, where the plugin folder includes the extension (for example `FalloutNV.esm`). `[documented: GECK, Facial Animation]`
- The base archive is `Fallout - Voices1.bsa`; each story DLC has `<DLC> - Main.bsa` and `<DLC> - Sounds.bsa`. `[documented: Fallout Wiki, BSA file]`
- The engine plays an Ogg Vorbis clip (`SFileTypeGame=ogg`) with a matching `.lip` (`SFileTypeLip=lip`). `SFileTypeSource=wav` names the source used to generate lips. `SFileTypeLTF=ltf` names a third lip-related extension whose role is undocumented. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` The `.ltf` role.
- New Vegas dialogue Ogg is 24 kHz, mono, variable bit rate around 64 kbps. `[documented: GECK, Facial Animation]`
- The GECK generates `.lip` files from the `.wav` source; the shipped GECK lacks the lip-generation data, which is why modders copy it from a later Creation Kit. `[documented: GECK, Facial Animation]`
- Localised voice is shipped by replacing the voice archive for the language, not by adding a language suffix to each clip. `[documented: Steam community guide]`
- `bBackgroundLoadLipFiles=0` keeps background lip loading off by default. `[documented: Fallout Wiki, Fallout.ini]`

Text-only localisations keep the English voice archive while showing translated subtitles; that combination is a documented player setup, not a special engine mode. `[documented: Steam community guide]`

### 3.6 Subtitles and interface strings

- `bGeneralSubtitles` covers speech outside a conversation; `bDialogueSubtitles` covers the conversation you entered. Both live in `[GamePlay]` of `FalloutPrefs.ini`. `[documented: community, subtitles]`
- `sGeneralSubtitles` and `sDialogueSubtitles` are GMST string labels in the Options menu. They do not control the toggles. `[documented: community, subtitles]`
- Subtitle text is the dialogue response text from the plugin; it is localised by the same mechanisms as the rest of the plugin text. `[documented: fopdoc, INFO]`
- `[LANGUAGE]` holds eleven system strings (`SDPad`, `SFailureMessage`, `SSysUtil_*`, `SThumbstick`). GECK lists them as unused in New Vegas. `[documented: GECK, Unused INI Settings]` Do not implement them as live UI strings.
- `[CopyProtectionStrings]` and `[GeneralWarnings]` carry localisable messages but have no known runtime consumer in the digital release. `[documented: Fallout Wiki, Fallout.ini]`
- The launcher's own strings are in its executable, not in any INI or plugin. `[hypothesis]`

### 3.7 Language selection and switching

`[General] sLanguage` is the only language selector in the INIs. Its shipped value is `ENGLISH`; the prefs copy overrides the INI copy. `[documented: Fallout Wiki, Fallout.ini]` `[Controls] iLanguage=0` is a separate, undocumented value; it is not the language selector. `[hypothesis]`

Changing `sLanguage` alone does not translate dialogue or voice. A player who set `ENGLISH` on a German install got an English interface but German dialogue and voice, because the data files stayed German. `[documented: community report]` The data that must be present is the translated master or language plugin, the voice archive, and the fonts.

The original has no runtime language switch. `[hypothesis]` A language change is a Steam depot change plus a restart, and the launcher and game can disagree until both are restarted. `[documented: community report]` The engine reads `sLanguage` once at start-up and caches the language token. `[hypothesis]`

The Epic release keeps saves under `Documents\My Games\FalloutNV_Epic\Saves`. `[documented: PCGamingWiki]` Community tooling reports its plugin list under `%LOCALAPPDATA%\FalloutNV_Epic`. `[documented: community report]` `[hypothesis]` Whether its INIs also move to an `_Epic` folder. The Bethesda.net build uses recompiled executables; the Microsoft Store build is documented only as a store listing. `[documented: PCGamingWiki]` The settings schema is the same; the folder differs.

## 4. TOML mapping and migration

### 4.1 Goals

- One typed home for every value OpenFNV acts on; unknown keys preserved, not dropped.
- Explicit precedence, so a migrated profile reproduces the original's resolved value, not the file that happened to be read last.
- No game data in the repository: original INI values, GMST tables, strings and fonts are read from the player's install.
- A one-way migration. OpenFNV reads the original files; it does not write them back. This keeps the original install reproducible and avoids fighting the launcher.

### 4.2 Proposed shape

Extend `openfnv.toml` rather than adding a second config file. The existing top-level `data_dir`, `game_data_dir` and `[target]` stay.

```toml
[settings]
# Resolved from the original files at migration time.
language = "english"          # sLanguage token, lower-case in our schema
difficulty = 2
subtitles = { general = false, dialogue = true }

[settings.display]
width = 1920
height = 1080
fullscreen = true
vsync = true                  # iPresentInterval, from Fallout.ini
adapter = 0
device = "..."                # sD3DDevice, diagnostic only

[settings.audio]
master = 1.0
music = 0.6
effects = 1.0
voice = 0.6

[settings.gameplay]
fps_clamp = 0
time_multiplier = 1.0

[settings.input]
mouse_sensitivity = 0.002
invert_y = false

[settings.unknown]
# Opaque round-trip of everything not modelled.
"General.bUseMyGamesDirectory" = "1"

[localisation]
encoding = "windows-1252"     # derived from language, overridable
voice_archive = "Fallout - Voices1.bsa"
font_1 = "..."
font_2 = "..."
font_3 = "..."
font_4 = "..."
font_5 = "..."
font_6 = "..."
font_7 = "..."
font_8 = "..."
font_9 = "..."

[[plugins]]                    # order is load order
name = "FalloutNV.esm"
enabled = true
source = "stestfile"          # stestfile | nam | plugins_txt | none

[gmst.overrides]
fMoveRunMult = 4.0

[gmst.strings]
# Only when a translated GMST set is installed, never committed.
```

Rules for the mapping:

- `b` → `bool`. Accept `0`/`1` and any non-zero integer as true; preserve the source text in `[settings.unknown]` when it was not `0`/`1`.
- `i` → `i32`, `u` → `u32`, `f` → `f32`.
- `r` → a named `Colour` type with four 0–255 components; three-component values get alpha 255.
- `s`/`S` → `String`, with paths and plugin names kept verbatim, not normalised.
- Section names with spaces and keys with spaces are legal; the TOML key is quoted. The flat `[settings.unknown]` map keeps `"Section.Key"` so a future typed field can be added without a migration.
- A key that appears in both `Fallout.ini` and `FalloutPrefs.ini` resolves to the prefs value, except `iPresentInterval` and `iRadialBlurLevel`, which resolve from `Fallout.ini`. The losing value is not stored.
- A duplicate section or key is a migration warning. The resolver takes the first section and, provisionally, the first key.
- `[Fonts]` paths and `[Voice]` extensions map to `[localisation]`; the rest of the font/voice machinery derives from the install.
- `[Launcher]` keys are not migrated. They belong to the launcher, not the game.
- Debug sections are migrated only when `--include-debug` is passed; `[TestAllCells]` is never enabled implicitly.

### 4.3 Migration order

`openfnv settings migrate` should:

1. Locate the install. On Windows, read `Installed Path` from the 32-bit registry view (fall back to `Wow6432Node`). Accept `--game-dir` and `OPENFNV_GAME_DATA_DIR` as explicit overrides.
2. Locate the user folder. Prefer the My Games path; if `bUseMyGamesDirectory=0`, use the install directory. Try the `_Epic` folder as well, for the Epic build.
3. Read `Fallout.ini`, then `FalloutPrefs.ini`, applying precedence. Do not read the template or presets as if they were user files; use them only to report keys the user never set and to fill a profile created with `--from-defaults`.
4. Resolve `sLanguage`, then the plugins: `.nam` force-loads, `STestFile1..10`, `plugins.txt`. Record the source of each enabled plugin.
5. Detect the localisation pattern: translated masters, `_lang.esp` files, string tables, voice archives and fonts that are present. Record what is missing, because a language the data does not support is a configuration error, not a silent fallback.
6. Write `openfnv.toml` and report every key that fell into `[settings.unknown]`, every precedence conflict and every unresolved name.
7. Re-read the written TOML and verify that the resolved values match the original resolution. This is the migration test.

### 4.4 What is not migrated

- `Installed Path`, `sD3DDevice`, `uVideoDeviceIdentifierPart*`, `iAdapter`: machine state. The install is located again on each machine.
- Steam Cloud copies: the local resolved profile is the input.
- `GECKCustom.ini` and `GECKPrefs.ini`: editor state.
- `Fallout_default.ini` and the quality presets: generation inputs, not profile state.
- `[LANGUAGE]` and `[CopyProtectionStrings]`: no runtime consumer.
- Any value whose only consumer is the launcher.

### 4.5 Data audit

`openfnv data-audit` (#196) is the right place to enumerate the unmodelled remainder:

- the union of INI sections and keys across the template, the user files and every preset;
- the GMST table with type, default source (executable or plugin) and winning record;
- the localisation inventory: language token, translated masters, `_lang.esp` files, string tables, voice archives, font files and glyph coverage;
- every archive the plugin set mounts.

The audit output is evidence, not a fixture. Fixtures use synthetic files; original values never enter the repository.

## 5. Open decisions

1. **Typed coverage.** Which keys get named fields in `Settings` and which stay opaque? Proposal: every class A and B key gets a field; class C stays opaque. The line needs an owner.
2. **Config home.** Extend `openfnv.toml`, or start a per-profile `settings.toml` now? Proposal: extend `openfnv.toml`; split when profiles land.
3. **GMST defaults.** The engine table is in the executable and the translated strings can be in plugins. Do we extract at runtime from the player's executable, generate a table from the GECK, or ship our own UI strings for our UI? Shipping the original strings is redistribution; a runtime extraction is a new dependency. This is the largest open decision.
4. **Encoding.** Decode to UTF-8 with a per-language code page and keep bad bytes, or keep raw bytes and decode at render time? Proposal: decode at the boundary, keep the raw form for rewrite.
5. **Language scope.** Support the eight PC languages, or also the console-only Japanese data if a player supplies it? Voice and fonts make the second expensive.
6. **Japanese encoding.** 932 (Shift-JIS) or UTF-8 for a PC Japanese dataset? xEdit 4 uses UTF-8 for modern games, but New Vegas data predates that. Needs an oracle sample.
7. **`FalloutCustom.ini`.** Emulate it as a real override layer, or treat it as a mod-provided file? GECK attributes it to JIP LN; the decompilation read order reports a custom INI. Needs one behaviour decision.
8. **Runtime setters.** Implement `SetINISetting`/`SetGameSetting` as session-only, matching the console, or persist them? Parity says session-only.
9. **Launcher parity.** Reimplement the launcher (device detection, presets, Data Files, language) or replace it with a TOML editor plus a data audit? The original's launcher is part of the first-run experience but not the simulation.
10. **Plugin activation.** Reproduce timestamp load order, or use `plugins.txt` order as modern managers do? Reproducing timestamps is faithful and hostile; a compatibility mode may be needed.
11. **`.nam`.** Honour force-load markers, or normalise everything through `plugins.txt` and warn when a `.nam` is present? Honouring them matches retail and explains why a shipped DLC cannot be unticked.
12. **Language plugins.** Auto-detect `_lang.esp` and place it directly after its master, or require the user to order it? The original force-loads the plugin but still leaves position to load order.
13. **Fonts.** Read the original `.fnt` atlases, or render text with our own font system and use the original only for measurements? Reading the original is closer to parity but couples us to the bitmap format.
14. **Glyph fallback.** Which fallback, and is it recorded as a deliberate divergence? A missing Cyrillic glyph must not become a silent box.
15. **Voice.** Play the original Ogg and use the original `.lip`, or synthesise lips? The `.lip` format and the 24 kHz Ogg are both needed for parity.
16. **Interface strings outside data.** Do we resolve main-menu/system strings from GMSTs, interface files, or executable strings? Needs an oracle diff of a localised install against English.
17. **Store variants.** Support the `_Epic` folder and the Bethesda.net recompiled executables, or scope to Steam/GOG?
18. **Steam Cloud.** Treat a cloud-restored prefs file as an input, or ignore cloud state?

## Sources

Public documentation:

- Fallout Wiki, [Fallout.ini](https://fallout.wiki/wiki/Fallout.ini) — sections, defaults, prefs override notes, parsing rules, file locations.
- GECK wiki, [INI Settings](https://geckwiki.com/index.php?title=INI_Settings) — property list, launcher generation, `FalloutCustom.ini`.
- GECK wiki, [Unused INI Settings](https://geckwiki.com/index.php/Unused_INI_Settings) — `[LANGUAGE]` and other dead keys.
- GECK wiki, [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings) — GMST defaults; `s*` settings are executable strings.
- GECK wiki, [Facial Animation](https://geckwiki.com/index.php/Facial_Animation) — voice directory, lip generation, Ogg format.
- GECK wiki, [GetINISetting](https://geckwiki.com/index.php/GetINISetting), [SetINISetting](https://geckwiki.com/index.php/SetINISetting), [SaveINIFiles](https://geckwiki.com/index.php/SaveINIFiles).
- Fallout Wiki, [Console commands (Fallout: New Vegas)](https://fallout.wiki/wiki/Console_commands_(Fallout:_New_Vegas)) — `SetGameSetting`, `SetINISetting`, `GetINISetting`, `SaveINIFiles`, and the `fMoveRunMult` default.
- Fallout Wiki, [Form ID](https://fallout.wiki/wiki/Form_ID) — the record override rule.
- fopdoc, [GMST](https://tes5edit.github.io/fopdoc/FalloutNV/Records/GMST.html) — record format and type selection.
- fopdoc, [INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) — dialogue response text.
- ReverseEngineering.wiki, [Bethesda localized strings](https://reverseengineering.wiki/index.php/Format:Bethesda_localized_strings_(STRINGS,_DLSTRINGS,_ILSTRINGS)) — table layout, no encoding marker, xEdit code-page behaviour.
- xEdit, [What's new in 4.0](https://tes5edit.github.io/whatsnew.html) — language-to-code-page table and `.cpoverride`.
- Bethesda Support, [What languages are supported in Fallout: New Vegas?](https://help.bethesda.net/app/answers/detail/a_id/54960) — English, French, German, Italian, Spanish.
- PCGamingWiki, [Fallout: New Vegas](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas) — configuration locations, localisation distribution, `.nam`, Epic layout, language table.
- Steam store API, [app 22380](https://store.steampowered.com/api/appdetails?appids=22380) — store language list.
- EN/PL/CZ/RU product listing, [Fallout: New Vegas EN/PL/CZ/RU](https://www.eneba.com/steam-fallout-new-vegas-en-pl-cz-ru-steam-key-europe) — Polish, Czech and Russian in one release.
- GameFAQs, [Fallout: New Vegas release data](https://gamefaqs.gamespot.com/xbox360/959557-fallout-new-vegas/data) — Japanese release date and platform.
- Japanese release announcement, [Japanese version specification](https://ameblo.jp/minimagic/entry-10636984829.html) — Japanese voice cast and content differences.
- Fallout Wiki, [BSA file](https://fallout.wiki/wiki/BSA_file) — shipped archive names per game and DLC.
- LOOT documentation, [Introduction to load orders](https://loot.github.io/docs/help/introduction-to-load-orders/) — timestamp order for Fallout 3/New Vegas.
- Step Modifications, [Fallout New Vegas default values for all valid INI settings](https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/) — recognised key set, prefs layout, launcher keys.

Community reports (secondary; used for behaviour the public docs do not cover):

- Steam Community guide, [English audio and foreign language subtitles](https://steamcommunity.com/sharedfiles/filedetails?id=1412373744) — per-language `Fallout - Voices1.bsa`.
- Nexus Mods thread, [Enable or disable subtitles](https://forums.nexusmods.com/topic/7693953-enable-or-disable-subtitles) — `bGeneralSubtitles` / `bDialogueSubtitles` location and the distinct `s*` labels.
- Steam Community discussion, [Hardcore rate adjustments](https://steamcommunity.com/app/22380/discussions/0/4701286908195085411) — `fHC*` defaults.
- Nexus Mods, [Simple Cyrillic Fonts](https://www.nexusmods.com/newvegas/mods/90276) — Cyrillic font replacement.
- ModDB, [Vanilla UI Plus font glyph thread](https://www.moddb.com/mods/vanilla-ui-plus/forum/thread/pt-br-fonts) — `.fnt` atlas and glyph coverage.
- Nexus Mods, [Fallout New Vegas fan Russian localisation](https://www.nexusmods.com/newvegas/mods/95921) and [Polish language-plugin discussion](https://www.reddit.com/r/FalloutMods/comments/a95397/) — the two text-distribution patterns.
- GameSA forum, [Fallout.ini keeps reverting to default](https://www.gamesas.com/fallout-ini-keeps-reverting-default-t30890.html) — template, presets and the Steam Cloud prefs copy.
- Steam Community discussion, [Fallout: NV does not appear to be installed](https://steamcommunity.com/app/22380/discussions/0/846958634238677310/) — the `Installed Path` registry value and its 32/64-bit views.
- SyncCrate, [Fallout: New Vegas setup](https://synccrate.app/games/fallout-new-vegas) — the `_Epic` plugin-list folder.

Repository pages:

- [The ESM container](../formats/esm-container.md#localized-strings) — localized flag, string tables, inline text.
- [BSA paths](../formats/bsa-paths.md) — archive and loose-file precedence.
- [Runtime](runtime.md) — bootstrap read order and the `iFPSClamp` / clock behaviour.

## Open hypotheses

- The engine never reads the template or preset INIs directly; only the launcher does.
- Which preset maps to Ultra, and whether applying a preset rewrites prefs as well as `Fallout.ini`.
- The running game does not read the `Installed Path` registry value; it inherits the working directory from the launcher.
- Which launch paths rewrite `Fallout.ini` and `FalloutPrefs.ini`, and whether Steam Cloud can beat a local edit.
- Case-insensitive INI lookup and the duplicate-key winner.
- The numeric parse failure mode: zero versus the built-in default.
- `bUseMyGamesDirectory` default and semantics.
- The mapping of the decompilation's "second settings collection", "renderer collection" and "custom INI" onto the files listed here.
- The English ESM holds only part of the GMST set, with the rest in the executable; the 129-of-1,445 split.
- GMST lookup by editor ID and last-loaded-record-wins when a plugin adds a new FormID.
- Any INI/GMST name collision sharing storage.
- Per-row voice availability for Czech and Polish.
- Exact `sLanguage` enum, case handling and unknown-token fallback.
- Whether a shipped install ever uses the localized-plugin string-table path.
- Which interface and main-menu strings come from GMSTs, interface files or textures.
- Font slot usage beyond the console and debug text.
- A `.nam` for each `_lang.esp` in localised installs.
- Epic and Microsoft Store settings behaviour beyond the folder name.
