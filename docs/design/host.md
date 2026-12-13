# Host

`openfnv-bevy` is the thin Bevy layer over `openfnv-game::Session`. It owns the window, devices and schedules; the session owns the fixed step. The facade exposes it as `openfnv::bevy`.

## Plugin

`OpenFnvSessionPlugin` initialises `SessionHost` and `ButtonInput<KeyCode>`, then chains three systems in `Update`:

1. `read_input` maps W/S to forward, D/A to right and Space to a jump request.
2. `debug_save` handles F5 and F9 through the session's debug save.
3. `step_session` forwards `Time::delta_secs` to `Session::step` and clears the jump request.

The order matters: input is sampled before the save keys and the fixed step, and the jump is consumed by the step that sees it.

## Session host

`SessionHost` holds the optional session, the current input and the optional debug save path. `SessionHost::new` wraps a loaded session; `pose` returns the current cell and pose for the camera. A host without a session is inert, which keeps menu and load screens out of the session code.

## Debug keys

F5 writes the debug save to the configured path. F9 loads it, rejecting a save from another cell. Failures are logged and do not stop the frame.

## Render stage

`OpenFnvRenderPlugin` spawns a 3D camera with MSAA off. On the first extract it reads the session and the game archives from the main world, builds `WorldScene` with Bevy's device and queue, and stores the scene with a `FrameRenderer`. Every frame it extracts the session pose, derives the eye and look point from the pose yaw and pitch, prepares the camera globals, and draws into the camera's view target after the main 3D pass. The pass clears depth to the standard range because our projection is not reverse-Z, and it selects the pipeline colour key from the actual target format.

The scene is built once. A later cell change rebuilds it; streaming and instancing follow with the first cell streaming ticket.

## Running

```sh
OPENFNV_GAME_DATA_DIR="/path/to/Fallout New Vegas/Data"   cargo run --release -p openfnv-app
```

WASD walks, Space jumps, E uses a load door, F5 saves the debug state to the temporary directory, F9 loads it and Escape closes the window. The camera follows the player capsule. The host watches the session cell and rebuilds terrain, static collision and the render scene when it changes. No HUD, actors or interaction are present yet. The window clears to the active weather's fog colour and draws a sky gradient from the weather's upper, horizon and lower rows. The session clock starts at 10:00 and advances with `TimeScale`, so the sky and the ambient/sunlight colours move through sunrise, day, sunset and night. Weather transitions and precipitation are still absent.
