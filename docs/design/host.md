# Host

`openfnv-host` is the thin Bevy layer over `openfnv-game::Session`. It owns the window, devices, menu, console and schedules; the session owns the fixed step. The facade exposes it as `openfnv::host`.

## Plugin

`OpenFnvSessionPlugin` initialises `SessionHost`, `StartMenu`, `ConsoleState`, keyboard and mouse input, mouse motion and scroll, then chains the update systems:

1. `menu::interact::interact` handles Escape, menu navigation, clicks and the chosen action.
2. `console::interact` handles the console toggle, typing, submit and backspace.
3. `menu::settings::interact` handles the generated linked settings controls.
4. `session_settings::apply` pushes changed schema-linked runtime settings into the session.
5. `step_session` samples gameplay input and advances `Session::step`; while a menu or console is open it clears input and leaves the session paused.
6. `session_settings::store_clock` writes the clock back into `debug.game_hour` without flagging a change.
7. `refresh_collision` requests a static-world rebuild for the current cell and radius.
8. `apply_collision` swaps in the prepared physics world when it matches the session cell.

The visual chain then updates the StartMenu, generated settings controls, console overlay and reticle before `update_cursor` releases or locks the pointer. Startup spawns the hidden menu and console overlays, loads the retail reticle textures and starts the collision worker.

## Session host

`SessionHost` holds the optional session and the current frame input. `SessionHost::new` wraps a loaded session; `pose` returns the current cell and pose for the camera. A host without a session is inert, which keeps menu and load screens out of the session code. `DataDirectory` holds the configured OpenFNV data directory; `saves_directory` returns its `saves` child for the save menu and console.

## UI state and rendering

Host menus and overlays keep data-driven state in `openfnv-ui`: `PagedList` bounds save/load pages to eight rows with previous/next actions, and `CachedText` tracks revisions for text widgets. The menu rebuilds save-list entities only when `list_revision` changes and computes row actions only while the menu is open. Save and load pages spawn only the visible page of entries. The console stores output and input revisions and rewrites its text nodes only when their content changes; visibility also updates only when the modal state changes.

`SaveCatalog` owns a named background scanner and caches directory scan results. Menu refresh requests a scan and immediately uses the cached entries; completed scans replace the menu entries only when the directory matches and the list changed. The save action inserts the new entry into the cache synchronously before the rescan, so the list is correct on the next frame.

## Controls

WASD moves, the mouse looks, Space jumps, E uses the reference under the reticle, and Shift is a temporary debug sprint that also boosts flight while flying. Escape opens or backs out of the pause menu, and `~` toggles the developer console. The console and menu own input while open: both clear gameplay input, pause the session and release the cursor with `CursorGrabMode::None`. Gameplay hides and locks the cursor again.

The pause menu has Continue, Save, Load, Settings, Help and Quit pages. Save lists the new-save row (`[NEW SAVE]`) followed by existing saves; Load lists saves newest first. Settings lists the generated pages linked from the settings schema (`Display` and `Graphics`) and each page is built from the schema fields. Help lists the current keyboard controls, and Quit exits through Bevy's `AppExit`.

Linked controls store the schema section and field keys and read or write the loaded `RenderSettings` resource through generated accessors. Toggle rows place the label on the left and a rounded switch on the right, and the accented knob moves right when on and left when off. When a conflicting setting is enabled, the disabled toggle row lowers the opacity of its label, track and knob and ignores clicks. The debug settings remain config-only: they are applied to the session through `session_settings::apply` but are not a menu page. See the generated [configuration reference](../configuration.md).

The Save page writes an OpenFNV `.ofsave` save into the normal data-directory save folder with a scrubbed file name; an existing row overwrites its file. Load restores the saved place, feet pose, clock globals and play time and closes the menu. Failures stay on the menu status line and are logged without stopping execution. The same format and save directory back the console's `save` and `load` commands. OpenFNV does not read or write retail `.fos` saves.

## Console

The developer console follows the retail overlay layout: a bottom-anchored semi-transparent panel with 15 visible output lines, a 2046-character input buffer and 50 command history entries. It accepts printable keys, Enter or Numpad Enter to submit, Backspace to delete and Escape to close. Supported commands are:

- `help` lists the command surface.
- `set gamehour to <hour>` sets the session clock.
- `setav speedmult <value>` scales the player's ground speed.
- `tcl` toggles free-flight collision.
- `fw <weather formid|editor id>` forces a loaded weather.
- `save [name]` writes a new numbered save or a named save.
- `load [name]` loads a named save or the newest readable save.
- `player.getpos [x|y|z]` prints reference feet position in game units.
- `player.getangle [x|y|z]` prints reference angles in degrees.

Unknown commands print `Script command "<name>" not found.` The console and menu never own input at the same time; Escape closes the console before it can open the pause menu.

## Reticle

The host draws the retail reticle with the shipped `Interface\HUD\glow_crosshair.dds` texture, switching to `glow_crosshair_filled.dds` while `Session::activation_target` returns an activatable reference under the view. The image is 64 by 64 HUD units at x = 2, y = 9 inside the 63 by 75 `ReticleCenter` tile, centred with the HUD's three-unit centre offset and scaled by the window height over the HUD's 960-unit reference height. The reticle is hidden while the menu or console is open. Missing textures log a warning and leave an empty image handle.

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

`OpenFnvRenderPlugin` in `openfnv-render` spawns a Bevy `Camera3d`, a directional light, global ambient light, the retail atmosphere and cloud dome, and the sun disc and glare billboards. It reads the session and the game archives from the main world, extracts `WorldScene` without a GPU, builds Bevy `Mesh`, `Image` and `StandardMaterial` assets, and spawns one entity per mesh.

Every frame it aims the camera from the session transform, updates the ambient and directional light, the clear colour and sun billboards from the weather and game hour, and keeps the sky root on the eye. When the session enters a new cell it despawns the old scene and its assets and builds the new window.

## Running

```sh
cargo run --release -p openfnv-app -- --game-data-dir "/path/to/Fallout New Vegas/Data"
```

Startup discovers the installed official plugins and add-ons, loads them in retail file-list order, and mounts their main archives in the same order. Use `fw` in the console to reach the scripted rain weathers in Goodsprings when testing weather transitions.

The camera follows the player capsule. The host watches the session cell and rebuilds terrain, static collision and the render scene when it changes. No retail HUD beyond the reticle, actors or general interaction are present yet.

The window clears to the active weather's fog colour and draws the retail atmosphere, cloud layers, sun disc and additive glare from the weather, climate and game hour. The session clock starts at 10:00 and advances with `TimeScale`, so the sky, sun and ambient/sunlight colours move through sunrise, day, sunset and night. Weather transitions blend the active and previous weather records. Precipitation draws the weather `MODL` models plus the activator roots enabled by the session's ObScript runtime, gated by the `graphics.precipitation` setting.
