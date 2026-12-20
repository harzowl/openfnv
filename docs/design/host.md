# Host

`openfnv-host` is the thin Bevy layer over `openfnv-game::Session`. It owns the window, devices, menu, console and schedules; the session owns the fixed step. The facade exposes it as `openfnv::host`.

## Plugin

`OpenFnvSessionPlugin` initialises `SessionHost`, `StartMenu`, `ConsoleState`, keyboard and mouse input, mouse motion and scroll, then chains the update systems:

1. `debug::toggle` handles the F3 diagnostic overlay and F4 debug panel toggles.
2. `screenshot_on_f12` saves an F12 screenshot to the data directory and queues its toast.
3. `quick_save_on_f5_f9` saves the debug quicksave on F5 and loads it on F9, queueing a toast for each outcome.
4. `menu::interact::interact` handles Escape, menu navigation, clicks and the chosen action.
5. `console::interact` handles the console toggle, editing keys, clipboard shortcuts, mouse selection, resizing and scrolling.
6. `debug::panel::interact_tabs`, `debug::panel::scroll`, `menu::settings::interact` and `debug::panel::cycle::interact_weather_cycle` handle the F4 panel tabs, scrolling, weather cycle and the shared linked settings controls.
7. `session_settings::apply` pushes changed schema-linked runtime settings into the session.
8. `step_session` samples gameplay input and advances `Session::step`; while a menu or console is open it clears input and leaves the session paused, and while the F4 panel is open it disables mouse look.
9. `session_settings::store_clock` writes the clock back into `debug.game_hour` without flagging a change.
10. `refresh_collision` requests a static-world rebuild for the current cell and radius.
11. `apply_collision` swaps in the prepared physics world when it matches the session cell.

The visual chain then updates the StartMenu, F4 panel visibility and tabs, generated settings controls and hover state, console overlay, F3 diagnostic readout, reticle and toast column before `update_cursor` releases or locks the pointer. Startup spawns the hidden menu, console, F3 readout, F4 debug panel and toast column, loads the retail reticle textures and starts the collision worker.

## Session host

`SessionHost` holds the optional session and the current frame input. `SessionHost::new` wraps a loaded session; `pose` returns the current cell and pose for the camera. A host without a session is inert, which keeps menu and load screens out of the session code. `DataDirectory` holds the configured OpenFNV data directory; `saves_directory` returns its `saves` child for the save menu, console and debug quicksave, and `screenshot_directory` returns its `screenshots` child for F12 captures.

## UI state and rendering

Data-driven UI state lives in `openfnv-ui`; the Bevy host only adapts input, layout and rendering. The crate owns the menu page, action and pagination model, generated settings pages and controls, console input, history, scrollback and completion models, and debug panel state. `PagedList` bounds save/load pages to eight rows with previous/next actions, and `CachedText` tracks revisions for text widgets and the cached F3 readout. The menu rebuilds save-list entities only when `list_revision` changes and computes row actions only while the menu is open. Save and load pages spawn only the visible page of entries. The console stores output and input revisions and rewrites its text nodes only when their content changes; visibility also updates only when the modal state changes.

`SaveCatalog` owns a named background scanner built through its `bon` builder and caches directory scan results. Its optional `SaveCatalogPolicy::default()` owns the response-queue and retry defaults; callers override only deliberate fields. Menu refresh requests a scan and immediately uses the cached entries; completed scans replace the menu entries only when the directory matches and the list changed. The save action inserts the new entry into the cache synchronously before the rescan, so the list is correct on the next frame.

## Controls

WASD moves, the mouse looks, Space jumps, E uses the reference under the reticle, and Shift is a temporary debug sprint that also boosts flight while flying. Escape opens or backs out of the pause menu, `~` toggles the developer console, F12 saves a screenshot with a top-right toast, and the debug F5/F9 keys save and load `<data-dir>/saves/quicksave.ofsave` with top-right toasts. F3 toggles the top-left diagnostic readout of once-per-second FPS, place and weather labels, pose, clock, flight, move speed and sprint state without taking cursor or gameplay input.

F4 toggles a centred debug panel with Debug, Display and Graphics tabs. The Debug page exposes move speed, game hour, flight, the HDR override toggle and HDR sliders plus a Cycle Weather button; Display changes vsync live, and Graphics changes anti-aliasing live. Opening F4 releases the cursor and pauses mouse look while movement keys still map; closing it locks the cursor again. The console and pause menu own input while open: both clear gameplay input, pause the session and release the cursor with `CursorGrabMode::None`. Gameplay hides and locks the cursor again.

The pause menu has Continue, Save, Load, Settings, Help and Quit pages. Save lists the new-save row (`[NEW SAVE]`) followed by existing saves; Load lists saves newest first. Settings lists the generated pages linked from the settings schema (`Display` and `Graphics`) and each page is built from the schema fields. Help lists the current keyboard controls, and Quit exits through Bevy's `AppExit`. The menu root is shown only while the menu is open; hidden pages ignore pointer input, and hovered enabled buttons, rows, settings controls and slider tracks receive a hover highlight.

Linked controls store the schema section and field keys and read or write the loaded `RenderSettings` resource through generated accessors. Both the pause menu Settings pages and the F4 debug panel use these controls. Toggle rows place the label on the left and a rounded switch on the right, and the accented knob moves right when on and left when off. When a conflicting setting is enabled, the disabled toggle row lowers the opacity of its label, track and knob and ignores clicks.

The debug settings stay out of the pause menu. `session_settings::apply` pushes the move speed, game hour and flight fields into the session, and the renderer reads the HDR override fields for the image-space pass. See the generated [configuration reference](../configuration.md).

The Save page writes an OpenFNV `.ofsave` save into the normal data-directory save folder with a scrubbed file name; an existing row overwrites its file. Load restores the saved place, feet pose, clock globals and play time and closes the menu. Successful and failed saves and loads queue top-right toasts; failures also stay on the menu status line and are logged without stopping execution. The same format and save directory back the console's `save` and `load` commands and the F5/F9 debug quicksave pair. OpenFNV does not read or write retail `.fos` saves.

## Console

The developer console is a bottom-anchored semi-transparent panel that starts at 50% window height. Dragging its top edge resizes it between 15% and 90% height through an 18-pixel hitbox; the HUD accent border thickens from 2 to 6 pixels around its center line while hovered without moving panel content. The panel has a two-character left gutter: the current input shows a prompt chevron and each past command line carries a green success or red failure circle, while normal output lines stay in the main column after the gutter. The panel keeps up to 10,000 scrollback lines, a 2046-character input buffer and 50 command history entries. The input row scrolls horizontally to keep the caret visible, and the output viewport clips long lines without wrapping. A draggable scrollbar appears on the right edge only when the output exceeds the visible viewport, with a low-opacity thumb that rises to partial opacity while hovered.

Text editing supports left/right arrows, Home/End, word movement with Ctrl/Alt and arrows, Shift selection, Ctrl/Alt+Backspace/Delete word deletion, Ctrl+Shift+Delete/Backspace, Ctrl+A select-all, and history browsing with Up/Down that skips duplicate commands. Key repeat follows the system keyboard repeat delay and rate: printable, deletion, cursor and navigation keys apply OS-generated repeated keyboard events (winit reads the Wayland compositor repeat settings and native repeats on other platforms), while Tab completion, Enter, Escape and shortcut chords ignore repeat events. The input text has a subtle dark outline and syntax highlighting: known commands are green, unknown commands red, strings and identifier arguments yellow, and numeric literals blue. The input caret is drawn as an accent bar on the left edge of its character cell and stays visible while the input scrolls. The output buffer supports click-drag selection, double-click word selection, triple-click line selection, copy/cut/paste through the system clipboard, mouse wheel scrolling, PageUp/PageDown and Ctrl+Up/Down scrolling. Escape closes the console; Enter or Numpad Enter submits.

The console parses and completes commands from the declarative command registry in `openfnv-obscript`: 205 console commands, 640 script functions and 16 parser keywords with names, aliases, opcodes, descriptions and parameter descriptors. Every entry is a Rust code declaration, and runtime parsing, completion and help use only that declaration registry. Command lookup is case-insensitive and follows script-before-console precedence. Reference prefixes use `ref.command`, `ref->command` or a quoted raw ID such as `"00104C0F".command`. Without a prefix, commands that resolve a target use the reference selected by `PickRefByID` while it is still loaded, including commands whose declaration does not require a reference; commands that require a reference fall back to the player when no selection exists. Player-only and global commands ignore the selection. Closed-set completion values come from their owning argument types. Implemented console and script commands expose their shared `ObscriptCommand` derive field schema as PascalCase argument names and kinds; free-form arguments show one muted disabled type hint such as `<Amount: number>` that cannot be hovered, clicked or accepted, while fixed-choice arguments remain selectable. Accepting a completion or pressing Space after a Tab-completed token automatically appends a following required argument when it has exactly one selectable choice, such as `to` after `set gamehour`. Non-runnable declarations use their declared fallback parameter descriptors and remain non-executable. A compact borderless translucent suggestion popup floats above the command line, anchored to the left edge of the argument at the caret and sized to its candidates; it is driven by the single argument at the caret: command or alias candidates for the command token, then only the current parameter's allowed candidates for each later token, with the selected row highlighted; it updates as the input changes, hides when the current argument has no fixed candidates, and supports keyboard and mouse selection: Tab or Shift/Ctrl+Down cycles forward, Shift+Tab or Shift/Ctrl+Up cycles backward while a selectable candidate is present, hovering a row highlights it, clicking accepts it and the wheel scrolls long candidate lists. When no completion can cycle, Ctrl+Up/Down scrolls output and Up/Down browses history as before. The `help` command lists the console and script scopes in retail format and filters them case-insensitively, including loaded game settings when a search term is given.

Every command and parser keyword has one declarative definition in `openfnv-obscript`; console host behavior is provided through `ConsoleHost`. The definition supplies metadata, argument schema or fallback parameters, parsing, console result formatting, dispatch and registration. Console-scope definitions execute through the host console adapter; script-scope definitions invoked from the console execute through `Session::execute_console_command` against the script runtime, so no command has a separate console handler. Declarations marked `unimplemented` with `blocked = <subsystem>`, `unused` or parser scope remain known to parsing and checks without registering a runnable handler; non-runnable declarations are grouped by owning subsystem.

Supported commands are:

- `Help [search]` lists and filters the tables.
- `set gamehour to <value>` sets the session clock.
- Actor commands cover actor-value reads and edits (`GetActorValue`, `SetActorValue`, `ModActorValue`, `ForceActorValue`, `DamageActorValue`, `RestoreActorValue`, `GetBaseActorValue`, `GetPermanentActorValue`, `GetHealthPercentage`, `GetFatiguePercentage`, `ResetHealth`, `GetActorValueInfo`), level and player skill or attribute adjustments, identity checks, death state (`KillActor`, `KillAllActors`, `Resurrect`, essential flags, dead counts, time and cause), factions and reactions, disposition, perks, crime counts and actor flags. `SetActorValue` / `SetAV` with `speedmult <value>` also scales the player's ground speed. `ToggleGodMode` / `TGM` and `ToggleDemigodMode` toggle the player invulnerability state shared by scripted kills and damage; the console accepts the full actor-value label set for actor-value arguments.
- `ToggleCollision` / `TCL` toggles free-flight collision.
- `ForceWeather` / `fw <weather> [override]` forces a loaded weather form or editor ID immediately.
- `SetWeather` / `sw <weather> [override]` selects the next weather form.
- `ReleaseWeatherOverride` / `rwo` releases a pinned weather override.
- `SaveGame` / `save <name>` writes a named OpenFNV save.
- `LoadGame` / `load <name>` loads a named OpenFNV save.
- `PickRefByID` / `PRID <reference>` selects a loaded reference by FormID or editor ID as the default console target; `DeleteReference` / `zap` deletes the selected or explicit non-player reference.
- `CenterOnCell` / `COC <cell|worldspace>` moves the player to an interior cell by name or worldspace fallback; `CenterOnExterior` / `COE <x> <y>` and `CenterOnWorld` / `COW <worldspace> <x> <y>` move to exterior grid cells and close the console on success.
- `GetPos <x|y|z>` and `GetAngle <x|y|z>` print the player's or selected reference's position in game units and angles in degrees.
- `SetGameSetting` / `SetGS <setting> <value>` writes a loaded game setting by editor ID according to its type prefix and echoes `GameSetting <name> >> <value>`; missing settings echo `GameSetting <name> >> NOT FOUND`.
- `SetINISetting` / `SetINI <setting:category> <value>` writes the live schema field recorded under that original INI name and echoes `INISetting <name> >> <value>`; missing settings echo `INISetting <name> >> NOT FOUND`.
- `GetINISetting` / `GetINI <setting:category>` reads the live schema field recorded under that original INI name and echoes `INISetting <name> >> <value>`.
- `RefreshINI` restores the live settings view from the loaded configuration or the last `SaveIniFiles` snapshot.
- `SaveIniFiles` snapshots the live settings view in memory so `RefreshINI` can restore it; it never writes retail INI files.
- `Show` / `TST <value>` echoes `Value = <value>` with four decimal places.
- `ShowVars` / `SV` prints a reference's base-form script locals first, then scripted container item locals in inventory order. Reference-valued locals echo as eight-digit FormIDs, string-flag locals as decimals and other locals with four decimals; a script with no variables prints `No variables in script <name>`. When the target has no attached script and no scripted inventory items, it returns the loaded global header and entries in insertion order with script overrides and type-formatted values.
- `ShowInventory` / `INV` prints the holder name, reference FormID and distinct item count followed by one line per stack with count, display name, FormID, weapon or armor condition and worn or non-playable suffixes; items with a `BIPL` link also print the biped model form-list line and each child form line. Empty inventories print nothing.
- `ToggleScripts` / `TSCR` toggles session script processing and echoes `Script processing enabled.` or `Script processing disabled.`.

The game-setting and INI commands follow [ADR 0016](../adr/0016-own-settings-and-ini-provenance.md): GMST values come from loaded game data, while original INI names resolve to fields carrying matching `legacy_field` metadata in the live `RenderSettings` view. Floats echo with two decimals, booleans as `1` or `0`, and strings raw. `RefreshINI` and `SaveIniFiles` operate only on the in-memory settings snapshot and never read or write retail configuration files.

Unknown commands print `Script command "<name>" not found.`. Commands declared without a runnable implementation print `Command "<name>" is not implemented.`. The complete command index, documentation links and prerequisite issue links live in the code declarations and #405. A guarded check requires every declaration to be classified as implemented, parser, unused or blocked, every runnable entry to carry one canonical declarative definition with audit paths, and every non-runnable entry to carry its blocker or scope metadata. `cargo run --package xtask -- check` rejects parallel handler registrations, duplicate opcodes, conflicting runnable names or aliases, inconsistent scope/status/blocker metadata, runnable implementations of unimplemented declarations, missing documentation or audit paths, and fallback parameters on runnable definitions. The console and menu never own input at the same time; Escape closes the console before it can open the pause menu.

## Reticle

The host draws the retail reticle with the shipped `Interface\HUD\glow_crosshair.dds` texture, switching to `glow_crosshair_filled.dds` while `Session::crosshair_target` returns an enabled interactable under the view, including load doors, containers, terminals, activators, furniture, items and actors. The image is 64 by 64 HUD units at x = 2, y = 9 inside the 63 by 75 `ReticleCenter` tile, centred with the HUD's three-unit centre offset and scaled by the window height over the HUD's 960-unit reference height. The reticle is hidden by the start menu, debug panel, opening modals, active dialogue or topic menu, disabled movement controls and the `gameplay.crosshair` setting (`bCrossHair`); the developer console leaves it visible like the retail HUD. Missing textures log a warning and leave an empty image handle.

## Diagnostics

The app writes a console log and a daily file log under the OpenFNV data
directory. `--trace` adds a Chrome Trace Event Format report; see
[diagnostics](diagnostics.md). The report path is printed at startup and can be
overridden with `--trace-out`. The default filter logs state transitions and
cell/batch boundaries; per-frame detail stays at trace level and costs nothing
unless tracing is enabled. Paths and diagnostics come from the generated
settings schema; see the [configuration design](configuration.md) and the
generated [reference](../configuration.md).

## Render stage

`OpenFnvRenderPlugin` in `openfnv-render` spawns a Bevy `Camera3d`, a directional light, global ambient light, the retail atmosphere and cloud dome, and the sun disc and glare billboards. It reads the session and the game archives from the main world, extracts `WorldScene` without a GPU, builds Bevy `Mesh`, `Image`, `WorldMaterial` and `TerrainMaterial` assets, and spawns one entity per mesh.

Every frame it aims the camera from the session transform, updates the ambient and directional light, the clear colour and sun billboards from the weather and game hour, and keeps the sky root on the eye. When the session enters a new cell it despawns the old scene and its assets and builds the new window.

## Running

```sh
cargo run --release -p openfnv-app -- --game-data-dir "/path/to/Fallout New Vegas/Data"
```

Startup discovers the installed official plugins and add-ons, loads them in retail file-list order, and mounts their main archives in the same order. Use `fw` in the console to reach the scripted rain weathers in Goodsprings when testing weather transitions.

The camera follows the player capsule. During dialogue the host resolves the active speaker's skeleton `Bip01 Head` anchor and head-mesh bounding sphere from the shared model cache, transforms it by the actor's effective reference transform and scale, and publishes it to the session for the focus camera. The host watches the session cell and rebuilds terrain, static collision and the render scene when it changes. No retail HUD beyond the reticle, actors or general interaction are present yet.

The window clears to the active weather's fog colour and draws the retail atmosphere, cloud layers, sun disc and additive glare from the weather, climate and game hour. The session clock starts at 10:00 and advances with `TimeScale`, so the sky, sun and ambient/sunlight colours move through sunrise, day, sunset and night. Weather transitions blend the active and previous weather records. Precipitation draws the weather `MODL` models plus the activator roots enabled by the session's ObScript runtime, gated by the `graphics.precipitation` setting.
