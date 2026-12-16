# World state

This is the runtime world decided in [ADR 0009](../adr/0009-object-model-and-bevy-boundary.md). The crate is `openfnv-world`, exposed as `openfnv::world`.

## Ownership

- `World` owns a form arena. Every record, including cells and references, has a `Form` header with its resolved FormID, record kind and raw flags.
- Typed tables hold static, worldspace, weather, climate, global, script and quest components keyed by the form handle. Activators (`ACTI`) share the static component used by doors and statics.
- Cell data is a separate arena. A cell stores its form handle, its worldspace, its decoded definition and its references in load order.
- Reference data is a separate arena. A reference stores its own form handle, its base form, its parent cell, its decoded transform, enable-state parent and initially-disabled flag.

## Operations

- `add_form` rejects a duplicate FormID; the plugin loader resolves overrides before it reaches the world.
- `cell_in_grid` finds an exterior cell by worldspace and grid coordinate.
- `reference_enabled` follows `XESP` parents, inverting at opposite links; a missing or cyclic parent falls back to the reference's own initially-disabled flag.
- `references_in_window` selects enabled references by world position, so the worldspace persistent cell's map-wide references are filtered to the loaded window.
- `cells_around` returns the center cell and its exterior neighbours within a grid radius, in arena order. Interior cells return only themselves.
- `set_static` and `set_worldspace` require the matching record kind; `set_static` accepts `STAT`, `MSTT`, `DOOR` and `ACTI` forms.
- `set_script` and `set_quest` store `SCPT` and `QUST` components; `quests()` iterates loaded quests in form insertion order for the script scheduler.
- The weather state exposes `is_raining`, which checks the rain flag of the current and previous weathers against their transition thresholds.
- `add_cell` stores a new cell and rejects a duplicate cell form.
- `upsert_cell` replaces an existing cell's definition and worldspace while keeping its references.
- `place_reference` validates the reference kind, the base form and the cell, and checks that the definition's base FormID matches the base handle. An existing reference form is replaced in place and moved between cells when needed.
- `move_reference` removes the handle from the old cell, updates the reference and appends it to the target cell.
- `remove_reference` removes the reference from its cell, then removes the reference form header.
- `remove_cell` removes the cell and cascades to its references and their form headers.

Handles are runtime-only. Saves use FormID, RefID and aliases; a lookup by FormID goes through the world index.

## Tests

Unit tests cover form lookup, component kinds, ordered cell references, moves, deletion, cascade, duplicate FormIDs, base mismatches, stale handles, enable-state evaluation and window selection, worldspace attachment, climate weather selection, script and quest storage, and the rain flag check.

## Spawn

`entry_spawn` implements the engine's centre-on-cell search. It starts at the cell centre (`grid * 4096 + 2048` on each axis, origin for an interior) with the default rotation, then scans references in load order while skipping deleted (`0x20`) and out-of-cell references. It keeps the first usable built-in `COCMarkerHeading`, `XMarkerHeading` and `XMarker`, the first usable door teleport destination, the first static reference and the last usable reference. The final pose prefers `COCMarkerHeading` (position and rotation), then `XMarkerHeading` (position and rotation), then `XMarker` (position), then the teleport destination, first static reference and last usable reference.

In an exterior cell with a landscape, the final height is raised to at least the bilinearly sampled `LAND` height and the cell's water height. The loader resolves each `XTEL` door FormID so the search can follow the far side's teleport position.
