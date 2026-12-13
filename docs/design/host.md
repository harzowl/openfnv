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

This slice has no render output. The next stage creates the window camera and registers the `openfnv-render` frame as a custom Bevy render node, using Bevy's device and queue. The plugin stays the only place that maps keys and frames to the session.
