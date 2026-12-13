# Session

`openfnv-game` owns the playable loop. It is Bevy-free and exposed as `openfnv::game`, so a headless test and the host run the same order.

## Ownership

A `Session` owns the runtime `World`, the `PhysicsWorld`, the player `Character`, the current cell handle and the `PhysicsClock`. It builds the terrain collider from the cell's `LAND` heights, places the capsule above the entry pose and starts the clock at one.

## Step order

1. Advance the clock by the host delta. The clock clamps and returns zero to three fixed steps.
2. For each step, map the input axes through the player yaw and move the capsule with the step quantum.
3. Step physics with the same quantum.

The order matters: the character move reads the colliders from the previous step, then the physics step commits the kinematic position.

## Input

`Input` carries forward, right and jump. Forward and right are axes, not key codes; the host maps keys or sticks to them. A jump is a request for that frame; the physics layer only accepts it when the character is grounded.

## Save and load

`save` writes the debug state from `openfnv-save`: cell, capsule centre and rotation (pitch, roll, yaw). `load` rejects a save from another cell and teleports the capsule to the stored pose. Inventory, actor values and world state are deferred with the retail save format.

## Host boundary

The Bevy host owns the window, input devices and frame scheduling. It creates the world with the loader, constructs one session, forwards input and delta, and reads `pose` for the camera. It never owns the step order.
