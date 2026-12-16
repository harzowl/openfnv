# Host

`openfnv-host` is the thin Bevy layer over `openfnv-game::Session`. It owns the window, devices and schedules; the session owns the fixed step. The facade exposes it as `openfnv::host`.

## Plugin

`OpenFnvSessionPlugin` initialises `SessionHost` and `ButtonInput<KeyCode>`, then chains three systems in `Update`:

1. `read_input` maps W/S to forward, D/A to right and Space to a jump request.
2. `debug_save` handles F5 and F9 through the session's debug save.
3. `step_session` forwards `Time::delta_secs` to `Session::step` and clears the jump request.

The order matters: input is sampled before the save keys and the fixed step, and the jump is consumed by the step that sees it.

## Session host

`SessionHost` holds the optional session, the current input and the optional debug save path. `SessionHost::new` wraps a loaded session; `pose` returns the current cell and pose for the camera. A host without a session is inert, which keeps menu and load screens out of the session code.

## Diagnostics

The app writes a console log and a daily file log under the OpenFNV data
directory. `--trace` adds a Chrome Trace Event Format report; see
[diagnostics](diagnostics.md). The report path is printed at startup and can be
overridden with `--trace-out`. The default filter logs state transitions and
cell/batch boundaries; per-frame detail stays at trace level and costs nothing
unless tracing is enabled. Paths and diagnostics come from the generated
settings schema; see the [configuration design](configuration.md) and the
generated [reference](../configuration.md).

## Debug keys

F5 writes the debug save to the configured path. F9 loads it, rejecting a save from another cell. Failures are logged and do not stop the frame.

## Debug crosshair

While the retail HUD is absent, the host draws a temporary centred text crosshair with a thin black outline. It shows `><` by default and `[><]` when `Session::activation_target` returns a load door. The crosshair is removed with the retail reticle under [#292](https://github.com/harzowl/openfnv/issues/292).

## Render stage

`OpenFnvRenderPlugin` in `openfnv-render` spawns a Bevy `Camera3d`, a directional light, global ambient light, the retail atmosphere and cloud dome, and the sun disc and glare billboards. It reads the session and the game archives from the main world, extracts `WorldScene` without a GPU, builds Bevy `Mesh`, `Image` and `StandardMaterial` assets, and spawns one entity per mesh.

Every frame it aims the camera from the session transform, updates the ambient and directional light, the clear colour and sun billboards from the weather and game hour, and keeps the sky root on the eye. When the session enters a new cell it despawns the old scene and its assets and builds the new window.

## Running

```sh
cargo run --release -p openfnv-app -- --game-data-dir "/path/to/Fallout New Vegas/Data"
```

WASD runs, Shift is a temporary debug sprint, Space jumps, and E uses the load door under the crosshair. Shift also boosts flight while flying.

For the temporary Honest Hearts rain check, add `--precipitation-test` (or `--set debug.precipitation_test=true`). It loads `HonestHearts.esm` alongside the base plugin, forces the add-on rain weather in Goodsprings and lets the scripted rain activators follow the player. The path is tracked by [#372](https://github.com/harzowl/openfnv/issues/372) until official add-on mounting covers normal play.

Press F3 to toggle the temporary debug overlay on a semi-opaque backing. It shows FPS, cell, region, worldspace, weather, climate, position, rotation, time and movement state.

Press F4 to toggle the temporary centred debug panel. The panel has a fixed height of 80% of the window with a 600-pixel minimum, and its content scrolls with the mouse wheel. Its category tab bar is generated from config sections linked with `in_game`:

- **Debug** exposes the linked character speed and game-hour sliders with their reset buttons, the flying toggle, and the temporary Cycle Weather button. Cycle Weather forces the next weather referenced by the active climate or weather region.
- **Display** changes vsync live.
- **Graphics** changes anti-aliasing live.

Linked controls store the schema section and field keys and read or write the loaded settings resource through generated accessors. Toggle rows place the label on the left and a rounded switch on the right, and the accented knob moves right when on and left when off. When a conflicting setting is enabled, the disabled toggle row lowers the opacity of its label, track and knob and ignores clicks. Opening the panel unlocks the cursor and pauses mouse look; closing it locks the cursor again.

Press F5 to save the debug state to the temporary directory and F9 to load it. Press F12 to save a debug screenshot under `<data-dir>/screenshots` and show a temporary top-right toast.

The camera follows the player capsule. The host watches the session cell and rebuilds terrain, static collision and the render scene when it changes. No retail HUD, actors or general interaction are present yet.

The window clears to the active weather's fog colour and draws the retail atmosphere, cloud layers, sun disc and additive glare from the weather, climate and game hour. The session clock starts at 10:00 and advances with `TimeScale`, so the sky, sun and ambient/sunlight colours move through sunrise, day, sunset and night. Weather transitions blend the active and previous weather records. Precipitation draws the weather `MODL` models plus the activator roots enabled by the session's ObScript runtime, gated by the `graphics.precipitation` setting.
