# World state

This is the runtime world decided in [ADR 0009](../adr/0009-object-model-and-bevy-boundary.md). The crate is `openfnv-world`, exposed as `openfnv::world`.

## Ownership

- `World` owns a form arena. Every record, including cells and references, has a `Form` header with its resolved FormID, record kind and raw flags.
- Typed tables hold static-model, furniture, item, worldspace, weather, climate, global, script, quest, actor-base, faction, race, class, perk and voice-type components keyed by the form handle. Statics, movable statics, doors, activators (`ACTI`, `TACT`), terminals, placeable water and trees share the static-model component; `model_path` resolves a base form's placed model across the static-model, furniture and item components.
- Cell data is a separate arena. A cell stores its form handle, its worldspace, its decoded definition including `XOWN` owner and `XRNK` faction rank, its references in load order, its runtime owner override and its temporary public-place state.
- Reference data is a separate arena. A reference stores its own form handle, its base form, its parent cell, its decoded transform, enable-state parent, initially-disabled flag, `XLKR` linked reference, `ONAM` open-by-default flag, `XLOC` lock data (level, key, locked flag and broken-lock progress), `XOWN` owner and `XRNK` faction rank.
- Runtime ownership overrides live in the world and survive reference replacement: `reference_owner` and `cell_owner` prefer overrides over decoded owners, and clearing a reference owner records an explicit cleared override instead of falling back to the record. `cell_temp_public` tracks temporary public state separately from the permanent `DATA` public flag, and `cell_is_public` combines both.

## Indexes and operations

- `add_form` rejects a duplicate FormID; the plugin loader resolves overrides before it reaches the world.
- `cell_in_grid` reads the exterior `grid_cells` index keyed by optional worldspace and grid coordinate. A duplicate grid coordinate keeps the first inserted cell.
- `cells_around` walks only the grid buckets covering the requested square and sorts by arena slot, so results stay in insertion order without scanning unrelated worlds or the whole worldspace. Interior cells return only themselves.
- `references_in_window` walks bounded spatial `reference_buckets` keyed by worldspace and grid square, then sorts by arena slot to preserve reference order. `place_reference`, `move_reference`, `remove_reference` and `remove_cell` update both the cell lists and spatial buckets.
- Globals and weather have editor-ID indexes: `global_by_editor_id` keeps exact-case first-load order and `weather_by_editor_id` compares ASCII case-insensitively; both update when a form is replaced. Regions and quests keep explicit first-component order lists so iteration does not scan every form.
- `reference_enabled` follows `XESP` parents with constant memory and no per-reference allocation, inverting at opposite links; a missing or cyclic parent falls back to the reference's own initially-disabled flag.
- `references_in_window` selects enabled references by world position, so the worldspace persistent cell's map-wide references are filtered to the loaded window.
- `set_static` and `set_worldspace` require the matching record kind; `set_static` accepts `STAT`, `MSTT`, `DOOR`, `ACTI`, `TACT`, `TERM`, `PWAT` and `TREE` forms.
- `set_script` and `set_quest` store `SCPT` and `QUST` components; `quests()` iterates loaded quests in form insertion order for the script scheduler.
- The weather state exposes `is_raining`, which checks the rain flag of the current and previous weathers against their transition thresholds.
- `add_cell` stores a new cell and rejects a duplicate cell form.
- `upsert_cell` replaces an existing cell's definition and worldspace while keeping its references.
- `place_reference` validates the reference kind, the base form and the cell, and checks that the definition's base FormID matches the base handle. An existing reference form is replaced in place and moved between cells when needed.
- `move_reference` removes the handle from the old cell, updates the reference and appends it to the target cell.
- `remove_reference` removes the reference from its cell, then removes the reference form header.
- `remove_cell` removes the cell and cascades to its references and their form headers.
- `spawn_reference` allocates runtime reference FormIDs from `0xFF000800`, places a new reference in a cell and `delete_reference` removes it with its form header. `set_cell_public`, `set_cell_temp_public`, `set_cell_owner`, `set_reference_owner`, `add_form_to_form_list`, `add_leveled_item_entry` and `set_water_remap` edit runtime world state used by script commands; removing a reference or cell drops its ownership and temporary-public entries.
- Cell and worldspace lookups match editor IDs and display names ignoring ASCII case. `cells_share_name`, `cell_region_at`, `form_type_id`, `form_type_signature`, `reference_linked_ref`, `reference_parent_ref`, `reference_open_by_default`, `reference_lock_data`, `reference_owner`, `reference_owner_rank`, `cell_owner`, `cell_owner_rank`, `persistent_reference_count` and `reference_by_editor_id` expose the editable data to script commands.
- `set_actor_base`, `set_faction`, `set_race`, `set_class`, `set_perk` and `set_voice_type` store the actor-related components and reject mismatched record kinds. `actor_base_by_form`, `faction_by_form`, `race_by_form`, `class_by_form`, `perk_by_form` and `voice_type_by_form` read them; `is_faction`, `is_race` and `is_class` check loaded kinds; `reference_actor_base`, `reference_actor` and `reference_is_actor` resolve placed references to actor bases; `faction_record_relation` reads a faction record's relation toward another faction; and `set_actor_base_essential` updates the essential bit on a loaded actor base. Form-type reporting maps `FACT` to 8, `RACE` to 12, `CLAS` to 7, `PERK` to 86 and `VTYP` to 93, and distinguishes placed references `REFR` (58), `ACHR` (59) and `ACRE` (60).
- `WATR` records are kept as `RecordKind::Water` headers so water type remaps can validate their source and target forms.

Handles are runtime-only. Saves use FormID, RefID and aliases; a lookup by FormID goes through the world index.

## Tests

Unit tests cover form lookup, component kinds, ordered cell references, moves, deletion, cascade, duplicate FormIDs, base mismatches, stale handles, enable-state evaluation and window selection, worldspace attachment, climate weather selection, script and quest storage, actor-base/faction/race/class/perk/voice components and reference actor queries, reference and cell ownership overrides, temporary public state, the rain flag check, runtime reference spawn and delete, form-list and leveled-list edits, water remaps, cell flags, named lookups, form-type reporting, linked references and persistent counts. Index tests cover upserts, removal, replacing a reference position, moves between worlds and a 41 by 41 cell stress window with 2,000 spatial references.

## Spawn

`entry_spawn` implements the engine's centre-on-cell search. It starts at the cell centre (`grid * 4096 + 2048` on each axis, origin for an interior) with the default rotation, then scans the cell's references and, in an exterior cell, the worldspace persistent references positioned inside its grid square, newest first while skipping deleted (`0x20`) and out-of-cell references. It keeps the first usable built-in `COCMarkerHeading`, door teleport destination, `XMarkerHeading` and `XMarker`, the first static reference and the last usable reference. The final pose prefers `COCMarkerHeading` (position and rotation), then the door teleport destination (position and rotation), then `XMarkerHeading` (position and rotation), then `XMarker` (position), then the first static reference and last usable reference.

In an exterior cell with a landscape, the final height is raised to at least the bilinearly sampled `LAND` height and the cell's water height. The loader resolves each `XTEL` door FormID so the search can follow the far side's teleport position.
