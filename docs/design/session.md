# Session

`openfnv-game` owns the playable loop. It is Bevy-free and exposed as `openfnv::game`, so a headless test and the host run the same order.

## Ownership

The session owns the capsule, the `PhysicsWorld`, the player `Character`, the current cell handle, the `PhysicsClock`, the game hour and the ObScript `ScriptRuntime`. The session pose carries the capsule centre, rotation and the current eye height; the host adds the eye height for the first-person camera.

It builds terrain colliders from the `LAND` heights of the current cell and its exterior window sized by `graphics.grids_to_load`, sizes the character controller from the player skeleton's `BSBound` and loaded GMST settings, places the capsule above the cell's entry pose, and starts the physics clock at one and the game hour at 10:00, the retail sky's initial hour.

Each step also updates the controller's swimming state from the active cell's water height against the actor's feet and full height. Water covering at least 0.7 of the actor height enters the swimming state, where jumps use the `fJumpSwimmingMult` height multiplier.

Crossing a grid border updates the cell; `reset_static_collision` drops the old window, snapshots terrain under a short read lock, rebuilds terrain outside the lock and leaves the capsule at its current position for the host to add the new static colliders. When startup used `Loader::load_library_deferred`, the initial cell window is materialised before the session starts; later window requests are decoded and applied by a named deferred-cell worker, which updates the world under a short write lock and bumps a payload revision so scene and collision workers rebuild when the payload arrives. The frame thread never decodes deferred payloads. The game hour advances by the `TimeScale` global (30 game minutes per real minute in retail). Flying or a pending physics swap skips the fixed steps but still updates the cell, weather and scripts.

## Step order

1. Apply the look delta to the player rotation. This runs on every host frame, including frames where the clock returns no fixed step.
2. Update the dialogue focus camera: ease horizontal FOV toward `min(fDefaultFOV, atan(fDlgFocus * head_radius / distance) * 100)` over `fDialogZoomInSeconds` and turn the player heading and pitch toward the speaker head centre raised by `fDlgLookAdj`, using the retail start and stop thresholds and `fDlgLookMult`. The host supplies the head centre and radius from the speaker skeleton's `Bip01 Head` anchor and head-mesh bounds.
3. Advance the game hour by the host delta and the `TimeScale` rate.
4. Advance the fixed-step clock by the host delta. The clock clamps and returns zero to three fixed steps.
5. For each step, map the input axes through the player yaw and move the capsule with the step quantum.
6. Step physics with the same quantum.
7. On a use request, activate the load door under the view.
8. Update the current cell from the grid square under the capsule. When it changes, the host rebuilds terrain and static collision for the new window.
9. Advance the weather transition and run due quest scripts for the frame delta. The script host sees the player's feet, record rotation, interior state, rain and snow conditions, current weather, transition percentage, player cell and frame delta; weather commands requested by scripts and a player `SpeedMult` override are applied after the script run, and `active_weather_activators` exposes enabled script activators for the renderer.

The order matters: the character move reads the colliders from the previous step, then the physics step commits the kinematic position, and scripts run against the updated cell and weather.

## Script runtime

The session owns `openfnv_obscript::ScriptRuntime`. It schedules start-game-enabled quest scripts, drives the compiled script subset through a host adapter and keeps local, global, reference and actor overrides across frames. `Session::edit_actors` runs console actor edits through the same actor host surface as compiled scripts and syncs a player `SpeedMult` value into movement speed; the session also exposes actor-value, health, death, faction, disposition, perk and flag queries to the host. See [ObScript](obscript.md).

Opening AI actions select actor packages from package conditions, plan collision-aware routes toward reference destinations, apply `LookAt` facing and expose active idle metadata and looping state to the renderer. Package destinations use explicit radii or the retail reference-type defaults (furniture, marker, object bounds and fallback setting), and furniture targets walk to the closest enabled `BSFurnitureMarker` node published from the base model before taking that reference as their furniture; an actor clears the furniture when a non-furniture package replaces it, so the opening chair trigger follows Doc's `VCG01DocMitchellTravelToExamSpot` package instead of quest-stage constants. Opening trigger containment uses each placed reference's decoded `XPRM` box or sphere primitive (falling back to the base `OBND` bounds) against the player or actor capsule segment, so the couch, chair, Vig-o-matic and exit volumes match their shipped extents instead of fixed radii. Dialogue response views advance through each response line of a multi-line info and expose the active line's subtitle text, response sound and response-indexed voice asset. The dialogue camera keeps the player's first-person eye and uses the host-published conversation-partner head bound for retail focus zoom and turning during player-initiated conversations; scripted speech leaves the view unchanged, and `DialogueCameraView` carries the resulting horizontal FOV to the renderer. Package, idle and tutorial message state, along with current reference transforms, survive save and load through the opening snapshot. A committed JSON-lines opening state trace checks the full flow from wakeup through exit into Goodsprings, including every quest-stage/objective/control change, dialogue and topic presentation, checkpoints and the final Goodsprings state; see [the opening state trace](../../parity/opening-state-trace.md).

## Input

`Input` carries forward, right, jump, use and a look delta. Forward and right are axes, not key codes; the host maps keys or sticks to them. A jump is a request for that frame; the physics layer only accepts it when the character is grounded.

The use request activates the load door under the reticle. The view pick starts at the eye along the view: a ray finds the exact reference and a sphere sweep of radius 16 finds fuzzy candidates, which replace static geometry only when a line-of-sight ray reaches the touching point. Static and static-collection references stay off the fuzzy layer, matching the original layer filter.

The pick reads `iActivatePickLength` and `fActivatePickSphereRadius` from the game settings, falling back to the retail built-in reach of 150 units and the `Fallout_default.ini` radius of 16. The pick uses collision triangles and reference kinds because the engine does not yet load collision layers, actors or water, and it does not write the HUD target state. An activation target must be an enabled reference with an `XTEL` link.

The session resolves `XTEL` to the linked reference, switches to the destination cell, teleports the capsule and converts the reference rotation into the player look basis: yaw and pitch are mirrored and roll is zero. Gamebryo reference yaw turns clockwise from +Y and its pitch points down, while the player look basis turns counter-clockwise and its pitch points up.

The session holds the character at the destination until the prepared collision world swaps in, so the player cannot fall through an unloaded interior floor. The host then rebuilds collision and the scene. Interior cells have no landscape, so the window has no terrain. Console cell travel uses the same arrival path with the destination cell's entry pose, resolving interior cells or worldspaces by editor ID/name and exterior cells by grid coordinates.

The look delta is a `Rotation` in radians. The host passes `MouseMotion` with horizontal and vertical axes; `mouse_look` multiplies it by `fMouseSensitivity` (default `0.002`) before it reaches the session. Yaw wraps to `[-pi, pi)` and pitch clamps to `+/-1.553343` radians (89 degrees), the limits from `MobileObject::SetLooking`. Roll is not driven by the mouse.

## Save and load

The session writes and reads OpenFNV's own `.ofsave` save format through `openfnv-save`. `save_document` snapshots the current interior cell or exterior worldspace and grid, the player's feet position and reference rotation, the `GameHour` and `GameDaysPassed` globals, the play time and the plugin list into a numbered header. The document also stores dynamic inventory and equipment, character identity and creation state, script/quest/reference/furniture state, opening dialogue and actor AI state, and weather selection/transition state. `load` resolves the saved place, switches cells when needed, teleports the capsule to the saved feet pose, restores clock, weather, scripts, opening and character state, and reapplies script results. A missing cell or worldspace reports `MissingCell` or `MissingWorldspace`.

The host pause menu and developer console own save-file naming, listing and selection under `<data-dir>/saves`. F12 saves a PNG screenshot under `<data-dir>/screenshots` and confirms it with a top-right toast. The temporary debug save and text crosshair have been removed in favour of the project-owned save format, pause menu, schema-linked settings pages, console and retail reticle.

The F3 diagnostic readout and F4 debug panel, including the debug HDR override sliders, remain available for playtesting.

## Host boundary

The Bevy host owns the window, input devices and frame scheduling. It creates the world with the loader, constructs one session, forwards input and delta, and reads `pose` for the camera. It never owns the step order.
