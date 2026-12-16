# Session

`openfnv-game` owns the playable loop. It is Bevy-free and exposed as `openfnv::game`, so a headless test and the host run the same order.

## Ownership

The session owns the capsule, the `PhysicsWorld`, the player `Character`, the current cell handle, the `PhysicsClock`, the game hour and the ObScript `ScriptRuntime`. The session pose carries the capsule centre, rotation and the current eye height; the host adds the eye height for the first-person camera.

It builds terrain colliders from the `LAND` heights of the current cell and its exterior window sized by `graphics.grids_to_load`, sizes the character controller from the player skeleton's `BSBound` and loaded GMST settings, places the capsule above the cell's entry pose, and starts the physics clock at one and the game hour at 10:00, the retail sky's initial hour.

Each step also updates the controller's swimming state from the active cell's water height against the actor's feet and full height. Water covering at least 0.7 of the actor height enters the swimming state, where jumps use the `fJumpSwimmingMult` height multiplier.

Crossing a grid border updates the cell; `reset_static_collision` drops the old window, rebuilds terrain and leaves the capsule at its current position for the host to add the new static colliders. The game hour advances by the `TimeScale` global (30 game minutes per real minute in retail). Flying or a pending physics swap skips the fixed steps but still updates the cell, weather and scripts.

## Step order

1. Apply the look delta to the player rotation. This runs on every host frame, including frames where the clock returns no fixed step.
2. Advance the game hour by the host delta and the `TimeScale` rate.
3. Advance the fixed-step clock by the host delta. The clock clamps and returns zero to three fixed steps.
4. For each step, map the input axes through the player yaw and move the capsule with the step quantum.
5. Step physics with the same quantum.
6. On a use request, activate the load door under the view.
7. Update the current cell from the grid square under the capsule. When it changes, the host rebuilds terrain and static collision for the new window.
8. Advance the weather transition and run due quest scripts for the frame delta. The script host sees the player's feet, record rotation, interior state, rain and snow conditions, current weather and transition percentage; weather commands requested by scripts are applied after the script run, and `active_weather_activators` exposes enabled script activators for the renderer.

The order matters: the character move reads the colliders from the previous step, then the physics step commits the kinematic position, and scripts run against the updated cell and weather.

## Script runtime

The session owns `openfnv_obscript::ScriptRuntime`. It schedules start-game-enabled quest scripts, drives the compiled script subset through a host adapter and keeps local, global and reference overrides across frames. See [ObScript](obscript.md).

## Input

`Input` carries forward, right, jump, use and a look delta. Forward and right are axes, not key codes; the host maps keys or sticks to them. A jump is a request for that frame; the physics layer only accepts it when the character is grounded.

The use request activates the load door under the crosshair. The view pick starts at the eye along the view: a ray finds the exact reference and a sphere sweep of radius 16 finds fuzzy candidates, which replace static geometry only when a line-of-sight ray reaches the touching point. Static and static-collection references stay off the fuzzy layer, matching the original layer filter.

The pick reads `iActivatePickLength` and `fActivatePickSphereRadius` from the game settings, falling back to the retail built-in reach of 150 units and the `Fallout_default.ini` radius of 16. The pick uses collision triangles and reference kinds because the engine does not yet load collision layers, actors or water, and it does not write the HUD target state. An activation target must be an enabled reference with an `XTEL` link.

The session resolves `XTEL` to the linked reference, switches to the destination cell, teleports the capsule and converts the reference rotation into the player look basis: yaw and pitch are mirrored and roll is zero. Gamebryo reference yaw turns clockwise from +Y and its pitch points down, while the player look basis turns counter-clockwise and its pitch points up.

The session holds the character at the destination until the prepared collision world swaps in, so the player cannot fall through an unloaded interior floor. The host then rebuilds collision and the scene. Interior cells have no landscape, so the window has no terrain.

The look delta is a `Rotation` in radians. The host multiplies the mouse motion by `fMouseSensitivity` (default `0.002`) before it reaches the session. Yaw wraps to `[-pi, pi)` and pitch clamps to `+/-1.553343` radians (89 degrees), the limits from `MobileObject::SetLooking`. Roll is not driven by the mouse.

## Save and load

`save` writes the debug state from `openfnv-save`: cell, capsule centre and rotation (pitch, roll, yaw). `load` rejects a save from another cell and teleports the capsule to the stored pose. The debug state does not store the game hour yet. Inventory, actor values and world state are deferred with the retail save format.

The existing debug save, F3/F4 debug UI and temporary crosshair remain tracked in [#134](https://github.com/harzowl/openfnv/issues/134) until their retail replacements land.

## Host boundary

The Bevy host owns the window, input devices and frame scheduling. It creates the world with the loader, constructs one session, forwards input and delta, and reads `pose` for the camera. It never owns the step order.
