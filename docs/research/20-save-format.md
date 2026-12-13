# Original save format and compatibility

The original Fallout: New Vegas save is a compact, load-order-dependent snapshot of the forms the game has changed, plus a small set of global chapters that do not belong to any form. It is not a dump of the plugin files. The retail game is the oracle for every claim here; public format documentation and the public decompilation reconstruction supply the hypotheses that the oracle must confirm.[^oracle]

This note answers ticket #20 and unblocks the save/load implementation in #18.

## Decision this unblocks

OpenFNV will use the original `.fos` save as its compatibility boundary now, and will introduce a native save format later.

- **Read now.** Parse FNV 1.4.0.525 PC saves: magic, header, plugin list, file location table, global chapters, changed-form records, and trailing tables. Preserve every byte we do not model.
- **Write now.** Emit a file the retail game accepts: correct magic, versions, plugin block, recomputed offsets and counts, well-formed changed-form records, and the trailing tables. Unknown chapters and unknown payloads carried over from an imported save are re-emitted verbatim.
- **Fail closed.** If OpenFNV state contains something the original format cannot represent, or an imported save contains a chapter we cannot safely rewrite, the writer refuses rather than emitting a save that silently drops state.
- **Native format later.** Define a versioned, load-order-independent container with stable form keys, chunked sections and an explicit opaque-data escape hatch. The original `.fos` remains an import/export format permanently; it is not a transitional format to be removed.
- **Not byte-for-byte.** Compatibility means the retail game loads the file, the observable state matches, and the game can save it again. It does not mean reproducing Bethesda's exact byte order, screenshot, or timestamp.

The writer's first acceptance test is therefore a retail round trip, not a golden file comparison. The test tiers are defined in the parity docs.[^oracle]

## Save structure inventory

Confidence labels used below:

- **Documented** — a public format description or a published save parser/editor implements the field.
- **Reference** — observed in the public decompilation reconstruction; still a hypothesis until a retail capture confirms it.
- **Oracle pending** — no reliable public source; the capture method below must answer it.

### Top-level layout

All offsets are from the start of the file. The body is uncompressed on PC and little-endian.[^xedit-fnv-saves][^fnv-decomp]

| Order | Field | Size | Notes | Confidence |
| --- | --- | --- | --- | --- |
| 1 | Magic | 11 bytes | ASCII `FO3SAVEGAME`. FNV and FO3 share the magic. | Documented[^fos][^xedit-fnv-saves] |
| 2 | Header size | `u32` | Size of the metadata block between this field and the screenshot. | Documented[^wrye] |
| 3 | Header metadata | variable | Header version, FNV language string, screenshot dimensions, save number, player name, status, level, cell, duration. | Documented[^xedit-fnv-saves][^fos] |
| 4 | Screenshot | `3 * width * height` bytes | Raw three-byte RGB pixels, no row padding. | Documented[^xedit-fnv-saves][^fos] |
| 5 | Form version | `u8` | `0x1B` (27) for FNV 1.4.0.525. FO3 uses a different value, which is one way to tell the games apart. | Reference[^fnv-decomp]; confirm in capture |
| 6 | Plugin block size | `u32` | Size of the plugin count, separators and names. | Documented[^wrye] |
| 7 | Plugin block | variable | Active plugins in save-time load order. | Documented[^fos][^wrye] |
| 8 | File location table | 110 bytes | Nine `u32` fields and 74 unused bytes. Holds absolute offsets and counts for the chapters. | Documented[^xedit-fnv-saves] |
| 9 | Global data, first block | variable | Chapters 0 through 11, in order. | Documented shape[^xedit-fnv-saves]; reference order[^fnv-decomp] |
| 10 | Changed forms | variable | One record per changed or created form. Count is in the file location table. | Documented[^xedit-fnv-saves] |
| 11 | Global data, second block | variable | The final chapter, type 1000. | Documented shape[^xedit-fnv-saves]; reference order[^fnv-decomp] |
| 12 | Form ID table | variable | Count followed by full `u32` form IDs. The changed-form records index this table. | Documented[^xedit-fnv-saves] |
| 13 | Visited worldspace table | variable | Count followed by full `u32` worldspace IDs. Used by cell records. | Documented[^xedit-fnv-saves] |
| 14 | Trailing table | variable | Undecoded byte table. The reference reconstruction writes change history here. | Documented shape[^xedit-fnv-saves]; reference meaning[^fnv-decomp] |

The first and second global-data blocks are separated by the changed-form records. A reader must follow the file location table rather than assuming that all global data is contiguous.[^xedit-fnv-saves]

### Header

The FNV header documented by the public save parser inserts a 64-byte language field between the header version and the screenshot dimensions. The public FO3 page does not list that field, and Wrye Bash's FO3 parser omits it; treat the field as FNV-specific until a capture compares both games. The header version is `0x30` (48), not the form version and not the game version.[^xedit-fnv-saves][^fos][^wrye]

| Field | Type | Notes | Confidence |
| --- | --- | --- | --- |
| Header version | `u32` | `0x30` for the documented FNV format. | Documented[^xedit-fnv-saves][^fos] |
| Language | 64 bytes | Fixed-width, NUL-padded. Present in the FNV parser and the reference writer; the FO3 page and Wrye Bash's FO3 parser omit it. | Documented[^xedit-fnv-saves][^wrye] |
| Screenshot width | `u32` | Pixel width. The game writes 432 or 512 depending on aspect ratio. | Documented[^xedit-fnv-saves]; reference[^fnv-decomp] |
| Screenshot height | `u32` | Pixel height. | Documented[^xedit-fnv-saves] |
| Save number | `u32` | The number shown in the save list. | Documented[^xedit-fnv-saves][^fos] |
| Player name | length-prefixed string | `u16` byte length, then bytes, surrounded by `|` separators. | Documented[^xedit-fnv-saves][^fos] |
| Player status | length-prefixed string | The karma title shown in the save list, for example `Vault Martyr`. | Documented[^xedit-fnv-saves][^fos] |
| Player level | `u32` | Character level at save time. | Documented[^xedit-fnv-saves][^fos] |
| Player cell | length-prefixed string | The location string shown in the save list. | Documented[^xedit-fnv-saves][^fos] |
| Save duration | length-prefixed string | Formatted play time, `hours.minutes.seconds`. It is a string, not a tick count. | Documented[^xedit-fnv-saves][^fos] |

The public FO3 page describes the same fields without the language field; the FNV parser and the reference's save-header writer both include the extra fixed 64-byte field.[^fos][^xedit-fnv-saves][^fnv-decomp] The documented header has no wall-clock creation-time field, so any creation time shown by a save manager comes from the file's modified time, which is filesystem metadata.[^xedit-fnv-saves][^fos]

Length-prefixed strings in the header and body use a 16-bit byte length followed by bytes; they are not NUL-terminated. The fixed 64-byte language field is the exception. The encoding appears to be the game's Windows code page, not UTF-8. Treat non-ASCII names and locations as encoding-sensitive and confirm the exact code page in a capture.[^wrye][^oracle]

### Plugins and load order

The plugin block is the save-time load order:[^fos][^wrye]

| Field | Type | Notes |
| --- | --- | --- |
| Plugin count | `u8` | Number of active plugins, including masters. |
| Separator | `|` | One byte. |
| Plugin entry | repeated | `|`, `u16` name length, `|`, name bytes, `|`. |

The names, not the numeric indices, are the stable part of a save. A full FormID is 32 bits: the high byte is the load-order index, and the low 24 bits are the object index in that plugin. Index `00` is always the first master (`FalloutNV.esm`). Index `FF` is reserved for forms created in the save.[^formid]

The save's changed-form records do not store that full FormID. They store a three-byte save-local ID that indexes the save's Form ID table; that table contains the full 32-bit IDs. On load, the game converts each full ID's high byte from the saved plugin order to the current plugin order. The reference reconstruction keeps forward and reverse file-index arrays for exactly this remap.[^xedit-fnv-saves][^fnv-decomp][^formid]

Consequences:

- Reordering plugins without adding or removing any is legal and is remapped on load.
- Removing a plugin that the save used normally produces a missing-content refusal. The reference load path checks the saved plugin list and sets a missing-content flag instead of loading a partial world.[^fnv-decomp]
- Adding a plugin before an existing one changes every later high byte; the remap handles it only because the saved list is complete.
- The plugin count is one byte, and the FormID index is one byte. The practical maximum is 254 additional modules after the first master, with `FF` reserved for dynamic forms.[^formid]

### File location table

The table is 110 bytes: nine `u32` values followed by 74 unused bytes.[^xedit-fnv-saves]

| Field | Meaning |
| --- | --- |
| RefID array count offset | Absolute offset of the Form ID table. |
| Unknown table offset | Absolute offset of the trailing/unknown table. |
| Global data table 1 offset | Start of the first global-data block. |
| Changed forms offset | Start of the changed-form records. |
| Global data table 2 offset | Start of the final global-data block. |
| Global data table 1 count | Number of chapters in the first block. |
| Global data table 2 count | Number of chapters in the final block. |
| Changed forms count | Number of changed-form records. |
| Unknown count | Count for the trailing table. |

The offsets are absolute 32-bit file offsets, not section-relative. A writer must therefore build the body first or backfill the table after layout. The 74 unused bytes are preserved by a read-modify-write round trip until a capture proves they are ignored.[^xedit-fnv-saves]

### Global data chapters

A chapter is a `u32` type, a `u32` payload length, and that many bytes of payload. The first block carries types 0 through 11 in order; the second block carries type 1000. The reference save path writes exactly twelve chapters in the first block and one in the second.[^xedit-fnv-saves][^fnv-decomp]

| Type | Content | Confidence |
| --- | --- | --- |
| 0 | Miscellaneous stat counters, stored as 32-bit integers. The counter order is title-specific. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 1 | Player location: worldspace, grid cell, reference, XYZ position, and current quest/objective data including player level. | Documented[^xedit-fnv-saves] |
| 2 | World/data-handler state, including an actor-base table and a two-dimensional reference table. The reference loader maps this chapter to the main game-data object. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 3 | Global variables: a count and, per entry, a form ID and a 32-bit float value. Constant globals are omitted. | Documented[^xedit-fnv-saves]; reference saver[^fnv-decomp] |
| 4 | Process lists. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 5 | Combat state: combat groups, targets and pathing data. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 6 | Interface state. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 7 | Image-space effects and their timers. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 8 | Sky and weather. | Documented[^xedit-fnv-saves][^fnv-decomp] |
| 9 | Actor causes and related lists. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 10 | Radio state. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 11 | Audio playback state. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |
| 1000 | Selected magic item and finalization data. | Documented shape[^xedit-fnv-saves]; reference loader[^fnv-decomp] |

The global-variable chapter is how the game clock survives a save. `GameYear`, `GameMonth`, `GameDay`, `GameHour` and `GameDaysPassed` are ordinary global variables, all stored as floats regardless of their declared type. The calendar reads them back on load.[^fnv-decomp][^uesp-ob][^xedit-fnv-saves]

### Changed forms

A changed-form record is the unit of form state. The save contains only forms whose state differs from the plugin data, plus forms created during play. It does not contain every record in every plugin.[^xedit-fnv-saves][^fnv-decomp]

The record header is nine bytes, followed by a length and the payload:[^xedit-fnv-saves][^fnv-decomp]

| Field | Type | Notes |
| --- | --- | --- |
| RefID | 3 bytes | Save-local index into the Form ID table, not a full FormID. |
| Change flags | `u32` | A 32-bit mask. Bit meanings depend on the form type. |
| Form info | `u8` | Low six bits are the form type; high two bits select the payload length width. |
| Version | `u8` | `0x1B` (27) for FNV 1.4.0.525. |
| Payload length | 1, 2 or 4 bytes | Width selected by the top two bits of form info. The value is raw, not tagged. |
| Payload | variable | Initial-data block for references, then change-flag-driven data. |

The high-two-bit length code is a format quirk: `0` means one byte, `1` means two bytes, `2` means four bytes, and `3` is invalid. A reader must reject an invalid code rather than guessing.[^xedit-fnv-saves]

Inside a payload, nested element counts and variable-sized blocks use a different encoding: a one-, two- or four-byte value whose low two bits are a size tag, and whose upper bits are the value. Values below `0x40` use one byte, values below `0x4000` use two bytes, and larger values use four bytes. The maximum representable value is `0x3FFFFFFF`.[^fnv-decomp] Strings use a plain `u16` length followed by bytes.[^fnv-decomp]

Form types are the plugin record types, narrowed to those the save format knows: `REFR`, `ACHR`, `ACRE`, projectiles, `CELL`, `INFO`, `QUST`, `NPC_`, `CREA`, activators, containers, doors, items, and the remaining base-object types. The public save parser numbers them 0 through 54 in the same order as the game's form-type list.[^xedit-fnv-saves][^fopdoc]

### Form and reference state

The change flags select which payload blocks are present. The same bit means different things for different form types, so a reader must switch on the form type before interpreting the mask.[^xedit-fnv-saves]

For a placed reference (`REFR`), the important groups are:[^xedit-fnv-saves]

- form flags;
- moved: new position and rotation;
- Havok move: a length-prefixed physics snapshot;
- cell changed;
- scale;
- inventory;
- ownership extra;
- item condition and ammo extras;
- lock extra;
- open default state and open state;
- activating children;
- leveled inventory;
- animation;
- encounter zone, created-only and game-only extras;
- script extra.

For an actor reference (`ACHR`, `ACRE`), add:[^xedit-fnv-saves]

- life state;
- package data and package start location;
- merchant container;
- dismembered limbs;
- leveled actor;
- disposition modifiers;
- temporary, damage, override and permanent actor-value modifiers;
- process data: base, low, middle-low and middle-high process blocks;
- actor mover and pathing request;
- combat target and combat group membership.

The reference payload may begin with an initial-data variant. The variants cover a moved reference, a constructed reference, and a reference that changed cell or was promoted; they carry the baseline cell/worldspace, position, rotation, base form and flags. This is why a reference can carry position data before the ordinary change-flag blocks.[^xedit-fnv-saves]

For a cell (`CELL`), the save can carry flags, seen data, full name, ownership, exterior grid coordinates, and detach time. For a quest (`QUST`), see below. For a base object, the save can carry form flags, value/health, full name, and type-specific base data. Some base-form changes are list additions rather than replacements: form-list additions, leveled-list additions, water remaps, and created packages.[^xedit-fnv-saves]

### Actor values

FNV has a fixed actor-value table of 77 entries, indexed 0 through 76. Attributes, derived attributes, skills, AI attributes, conditions and integer variables occupy named ranges of that table.[^fnv-decomp]

The player is stored differently from other actors:[^xedit-fnv-saves][^fnv-decomp]

- The player record carries three arrays of 77 32-bit floats, plus a float state word.
- Other actors carry sparse modifier lists: a one-byte actor-value index and a 32-bit float modifier. Separate lists exist for temporary, damage, override and permanent modifiers.
- Disposition modifiers are a list of faction form ID plus float.
- NPC and creature base forms carry their own base data, attributes, AI data, spell list, skills, class, face, gender and race changes.

The sparse lists and the full player arrays both depend on the 77-entry table. Inserting, removing or reordering actor values would change the meaning of every save, so the table is part of the compatibility contract, not an implementation detail.[^fnv-decomp]

The reference reconstruction names the three player arrays as temporary modifiers, script modifiers and a further actor-value array; the exact semantic label of the third array is an open question until a capture compares it with in-game actor values.[^fnv-decomp]

### Quests

A quest is saved only when its state differs from the plugin record. The quest change flags are:[^xedit-fnv-saves][^fnv-decomp]

| Mask | Meaning |
| --- | --- |
| `0x00000002` | Quest flags. |
| `0x00000004` | Quest script delay. |
| `0x80000000` | Stage list. |
| `0x40000000` | Quest script locals. |
| `0x20000000` | Objective list. |

The stage list stores a count, then per stage: a one-byte stage index, a one-byte done flag, and a list of stage items. Each stage item has a one-byte item index, a has-date flag, and an optional 32-bit date. The objective list stores a count, then per objective a 32-bit objective index and a 32-bit state.[^xedit-fnv-saves][^fnv-decomp]

The player record also carries the player's quest log: quest/stage/log-entry triples and quest/objective pairs, plus the active quest and tracked objectives. The public definitions have no separate completed-quest list; completion and failure are derived from quest state.[^xedit-fnv-saves][^fnv-decomp]

Dialogue `INFO` records have a said-once flag but no payload for it in the public definitions; the flag itself is the state.[^xedit-fnv-saves]

### Scripts

Script state is stored in two places:[^xedit-fnv-saves][^fnv-decomp]

- A quest's script locals, under the quest script flag.
- A reference's script extra, which stores the script form ID and the variable list.

A script variable list is a variable-sized count followed by entries. Each entry has a 32-bit variable ID. If the high bit is set, the value is a reference and is stored as a 32-bit form ID; otherwise the value is a 64-bit double. A following byte says whether extended script-effect data is present, and if so, eight bytes follow. A final byte carries the on-load action flag for form version 21 and later.[^xedit-fnv-saves][^fnv-decomp]

Only non-zero variables are written. A variable that is absent on load keeps its default. The variable ID is the script compiler's stable identifier; changing a script's variable table between save and load can orphan a saved value, and the original logs a warning rather than failing the load.[^fnv-decomp]

Script-extender arrays and string variables are not part of the original `.fos`. NVSE writes them in a sibling `.nvse` co-save; the original game does not need that file to load the `.fos`.[^xedit-fnv-saves][^geck-nvse]

### Weather and time

The sky chapter stores:[^xedit-fnv-saves][^fnv-decomp]

- four weather form IDs: current, last, default and override;
- current game hour as a 32-bit float;
- last weather update time;
- current weather blend percentage;
- weather flags;
- water fog colour and fog height/power;
- sky mode.

The game clock is not a separate chapter. It is the set of time globals described above, plus the sky's current-hour field. A load must restore both or the sky and the calendar can disagree.[^fnv-decomp][^xedit-fnv-saves]

### Camera and player

No standalone camera chapter is present. Camera-relevant state is carried in the player record, and the camera is rebuilt from player state:[^fnv-decomp][^xedit-fnv-saves]

- first-person/third-person mode and the previous mode;
- first-person node and animation references;
- camera shake and transition fields;
- player marker position;
- player cell/worldspace and position;
- active quest, tracked objectives and quest log;
- perks, companion perks and entry-point perks;
- hardcore mode flags;
- enabled, disabled and fade-out reference lists;
- inventory, notes, topics, cards and other player-only lists.

The reference player record also carries the three actor-value arrays described above. On load the game positions the player, restores the mode flags, rebuilds the first-person node, and lets the camera derive its transform from the player and cell. The exact boundary between saved camera state and recomputed camera state is oracle-pending; the save has no standalone camera chapter.[^xedit-fnv-saves][^fnv-decomp]

### Trailing tables

The Form ID table is the identity layer for changed forms. It is a 32-bit count followed by 32-bit full FormIDs. Index 0 is empty; a changed-form RefID indexes this table. Forms created during play have full IDs in the `FF` range.[^xedit-fnv-saves][^formid]

The visited-worldspace table is a 32-bit count followed by 32-bit worldspace FormIDs. Cell records can then refer to a worldspace by a 16-bit index instead of repeating the full ID.[^xedit-fnv-saves]

The trailing table is read as bytes by the public parser. The reference reconstruction writes change history there. It is a candidate for verbatim preservation rather than semantic decoding in the first reader.[^xedit-fnv-saves][^fnv-decomp]

### 32-bit layout

The original PC build is 32-bit, and the save layout follows it:[^pcgaming]

- file offsets, chapter counts and full FormIDs are 32-bit;
- full FormIDs are 32 bits: 8-bit load-order index plus 24-bit object index;
- save-local RefIDs are 24-bit;
- change flags are 32-bit masks;
- floats are IEEE-754 binary32; script values are binary64;
- absolute file offsets mean the format has a 4 GiB ceiling;
- there is no implicit struct alignment: fields are packed at their declared widths, and reserved areas are explicit;
- the body is uncompressed on PC.[^xedit-fnv-saves][^fnv-decomp][^formid][^pcgaming]

## Original compatibility target

### In scope now

| Area | Target |
| --- | --- |
| Game | Fallout: New Vegas 1.4.0.525, PC, Steam app 22380. |
| File | `.fos` with `FO3SAVEGAME` magic, header version `0x30`, form version `0x1B`.[^pcgaming] |
| Contents | Vanilla, official DLC, and plugin mods that use forms present in the current load order. |
| Plugins | Full saved plugin list; remap by name when the current order differs. |
| State | Header, plugins, global chapters, changed forms, Form ID table, visited worldspaces, trailing table. |
| Unknown data | Preserved verbatim on read-modify-write. |
| Writer output | A file the retail game loads and can save again; not byte-identical to Bethesda's output. |

### Out of scope now

| Area | Reason |
| --- | --- |
| Fallout 3 saves | Same magic, different form version and header shape; a separate target. |
| Xbox 360 `.fxs` and `CON ` containers | Different container and endianness; not needed for the PC oracle. |
| NVSE `.nvse` co-saves | Extender-owned state with its own format and plugin chunks; the original game does not need it to load `.fos`. |
| Other game versions and recompiled Bethesda.net executables | Different build, not the pinned oracle. |
| Compressed saves | FNV PC saves are uncompressed; no compression field is present in the public FNV save definitions. |
| New-game saves before all chapter writers exist | The writer refuses rather than emitting empty required chapters. |

### Read rules

1. Validate the magic, header size, form version and every table count against the file length before allocating.
2. Treat offsets as absolute 32-bit file offsets. Reject offsets outside the file, overlapping chapters, or counts that cannot fit.
3. Reject an invalid length code (`3`) and a payload length that exceeds the remaining file.
4. Accept only the form types and change flags the reader models; preserve unknown payload bytes rather than dropping them.
5. Map the saved plugin list to the current load order by name. Report a typed missing-content error when a plugin is absent; do not silently remap to the wrong index.
6. Map save-local RefIDs through the Form ID table. Reject an out-of-range RefID.
7. Surface truncation, bad counts and unknown global chapter types as errors or preserved opaque chapters, never as panics.

These rules follow the public format definitions and the reference load path, and are the parser contract the format page should carry forward.[^xedit-fnv-saves][^fnv-decomp][^oracle]

### Write rules

1. Emit the magic, header version `0x30`, form version `0x1B`, plugin block in current load order, and a valid file location table.
2. Recompute every offset and count after the body is laid out. Never copy stale offsets from an imported save.
3. Write the twelve first-block chapters and the final chapter in the documented order, or preserve the imported chapters byte-for-byte.
4. Write changed forms with a valid RefID, 32-bit change mask, form type, version and length. Keep the Form ID table consistent with every RefID.
5. Preserve unknown global chapters, unknown trailing bytes and unknown payload tails verbatim.
6. Write only state the model owns. If an imported form has a change flag the writer does not understand, preserve its original payload; if it cannot be preserved, refuse.
7. Produce deterministic output for the same model and load order.
8. Run the retail acceptance test: load, observe, save again in the retail game, reload, compare semantic state.

The writer must not invent neutral values to fill gaps. That rule is already the project's parity rule for behaviour, and it applies to save data as well.[^oracle]

### Acceptance test

A save is original-compatible when all of the following hold:

- the retail game lists the save with the expected name, level, location and playtime;
- loading it produces no corrupt-save or missing-content message;
- the player is at the saved position and in the saved camera mode;
- actor values, quest stages/objectives, script variables, weather, game time and inventory match the capture;
- saving again in the retail game and reloading preserves the same observables;
- the game's own save after our load does not contain a new warning about dropped forms or scripts.

Byte identity is not an acceptance criterion. Semantic equivalence plus retail acceptance is.

## Capture method

The capture method follows the project's oracle rules: headless, muted, private, and hashed.[^oracle]

### Setup

- Use the pinned retail build (1.4.0.525, Steam app 22380) with a fresh profile.
- Fix the load order for a scenario and record the plugin names in order, each plugin's file hash, the game version, and the relevant INI settings.
- Do not load NVSE for vanilla captures. Extender captures are a separate series and do not gate the original-format target.
- Keep every `.fos`, screenshot and parsed dump in the private capture store outside the repository. Never attach a retail save, screenshot or decompiled output to an issue or commit.[^contrib]

### Capture matrix

| Scenario | State the capture must pin |
| --- | --- |
| New game, first save | Header fields, initial player location, initial globals, empty or minimal chapters. |
| Player level and karma | Header level, status string, player actor values, XP. |
| Player position and camera | Position/rotation, first/third person, previous mode, transition state. |
| Actor damage and healing | Sparse actor-value modifiers for a non-player actor, life state. |
| Inventory and equipment | Inventory list, equipped state, item condition, ammo. |
| Container and world reference | Lock state, open state, ownership, enable state, scale, animation. |
| Quest progress | Stage flags, stage dates, objectives, quest log entries, active quest. |
| Script state | Quest locals and a reference script with a non-zero variable; a reference-typed variable. |
| Weather and time | Four weather IDs, current hour, blend, fog/water, all five time globals. |
| Hardcore mode | Hardcore flag and the player lists that it affects. |
| Plugin reorder | Load the same save with two plugins swapped; record the remap and any warning. |
| Missing plugin | Remove one plugin; record the refusal and message. |
| Bad input | Truncate at each table boundary, corrupt the magic, change a count, change a length code. |

### Procedure

1. Reach the scenario state in the retail game, record the in-game observables, then save.
2. Copy the `.fos` to the private store and hash it.
3. Parse it with the read-only probe and write a parsed JSON dump. The probe prints field values, not raw game files.
4. Compare the parsed header with the save list and the recorded observables: name, level, location, playtime, screenshot dimensions, plugin list.
5. Compare the parsed state with the recorded state: actor values, quest stages/objectives, script variables, weather, time, inventory, camera mode.
6. Load the same save in the retail game and re-read the same observables. A field that does not survive load is a finding, not a parser bug to paper over.
7. For writer tests, have OpenFNV emit a `.fos`, load it in the retail game, repeat steps 4-6, then save in the retail game and compare the semantic state again.
8. For negative tests, record the exact retail response: refusal, missing-content message, remap, crash, or silent acceptance. A crash is behaviour and is captured as a failure.

The parser probe and the capture writer are development tools, not part of the game binary. They live under `tools/`, are read-only with respect to the game installation, and do not print host paths.[^agents]

### What to record

- Capture ID, scenario, step, game build, load order hash, save hash, timestamp.
- Plugin names in order and their hashes.
- Parsed header and table summary.
- Parsed global chapter types and lengths, including unknown chapters.
- Parsed changed-form headers: RefID, form type, change mask, version, payload length.
- The known semantic fields for the scenario.
- Retail observations before save and after load.
- The retail response to each negative test.

The committed fixtures are synthetic: a minimal header, a plugin block, a file location table, an empty chapter set, a single changed form, and a Form ID table. They are not retail saves.[^oracle]

## Migration to a modern format

The original format is the compatibility boundary, not the long-term internal model. A native format is justified because the original format has four structural problems:

- form identity depends on load order;
- save-local RefIDs are 24-bit indices into a table whose order is an implementation detail;
- sections are addressed by absolute 32-bit offsets;
- unknown data has no namespace, so extenders and future game state compete for the same bytes.[^xedit-fnv-saves][^formid]

### Design goals

| Goal | Consequence |
| --- | --- |
| Load-order independence | Store plugin name, master list and a content hash; resolve a form key at load time. |
| Stable identity | Key existing forms by plugin name plus 24-bit object ID; give created forms a persistent UUID. |
| Chunked sections | Type, version, length and checksum per section; no absolute offsets. |
| Lossless import | Keep an opaque `original` chunk for every imported `.fos` section and payload tail. |
| Explicit unknown data | A namespaced extension chunk, so an unknown feature is preserved without being interpreted. |
| Extender separation | An `extender` namespace for NVSE-style data, never mixed into core state. |
| Schema versioning | A container version and a per-section version. |
| Privacy | The screenshot is an optional attachment, not a mandatory part of the state blob. |

### Mapping

| Original field | Modern representation |
| --- | --- |
| Header metadata | `metadata` section: game build, player name, status, level, location, playtime, screenshot reference. |
| Plugin list | `plugins` section: ordered names, masters, hashes, optional original index. |
| File location table | Section table: no absolute offsets; each section has a type, version, length and checksum. |
| Global chapters 0-11, 1000 | Typed sections; unknown types stay as `opaque` sections with their original type and bytes. |
| Changed-form header | `forms` section: stable form key, typed component set, original change mask and version for round-trip. |
| 3-byte RefID | Stable form key, resolved through the plugin manifest. |
| Change flags | A set of named components, with the original mask retained for export. |
| Actor values | A map from actor-value ID to value, plus the original 77-slot arrays for exact export. |
| Quest stages/objectives | Stage and objective records keyed by quest form key and index. |
| Script variables | A map from script form key and variable ID to a typed value. |
| Weather/time | A `world` section with weather keys, sky state, and the game-clock globals. |
| Camera/player | A `player` section with mode flags and player state; camera transforms remain derived unless a capture proves otherwise. |
| Form ID table | Replaced by stable form keys; the original table is retained only in the import blob. |
| Trailing table | `opaque` section until decoded. |

### Stages

1. **Import only.** Read `.fos`, populate the canonical model, and keep the original bytes. No writer.
2. **Round-trip writer.** Re-emit an imported save with recomputed offsets and counts. Unknown data is byte-identical. Retail load and re-save must pass.
3. **Supported-state writer.** Edit known fields (player, actor values, quests, scripts, weather, time, inventory, references) and emit a new `.fos`. Unsupported imported state is preserved or the write is refused.
4. **Dual write.** Native save is authoritative; `.fos` export is generated on demand for the retail game.
5. **Native default.** New saves use the native format. `.fos` remains import/export indefinitely. Old saves are never rewritten in place without a backup and a verified round trip.

### Migration rules

- Never convert silently. Importing a `.fos` creates a native save only when the user asks for it or when a save is written; the original file stays untouched.
- Keep the original import blob until the native save has passed a retail export/import cycle.
- Do not use array position as identity. Actor values, quests and script variables are keyed by name or stable ID, not by slot.
- Do not let a load-order change renumber a saved form. Resolve names first, then fall back to an explicit missing-content error.
- Do not put extender state in core sections. A missing extender must not make the core save unreadable.
- Version every section. A newer reader may ignore an unknown section; an older reader must refuse a version it cannot interpret.

## Open questions

1. **Header version and form version.** The public definitions and the reference agree on header `0x30` and form version `0x1B` for FNV, but the first retail capture must confirm both for 1.4.0.525 and record whether any DLC or locale changes them.
2. **The 64-byte language field.** Public parsers call it language; the reference's save-header writer fills it from a settings string. Confirm its content on English and non-English saves, and whether the game rejects a mismatched value.
3. **String encoding.** Determine whether player names, locations and plugin names are written in the system code page, Windows-1252, or UTF-8. Capture a non-ASCII name.
4. **Trailing table.** Confirm that it is change history, whether the game requires it to be present, and whether an empty table is accepted.
5. **File location table unused bytes.** Confirm that the 74 unused bytes are ignored and can be zeroed, or must be preserved.
6. **Global chapter requirements.** Determine which of the twelve first-block chapters may be empty and which must contain a valid structure even in a new game.
7. **Version gates.** The reference load code contains version gates above the FNV form version. Capture saves from the pinned build and confirm which branches are live; do not assume every gate applies.
8. **Changed-form ordering.** Determine whether the game requires changed forms sorted by form type/ID, or whether any order is accepted. This decides whether the writer can stream forms in model order.
9. **Created forms.** Confirm the allocation rule for dynamic `FF` IDs, the Form ID table order, and how a created base object differs from a created reference.
10. **Camera state.** Establish which camera fields are saved, which are recomputed, and what happens to VATS, dialogue camera and first-person animations across a save/load.
11. **Quest aliases and dialogue.** Determine whether quest aliases, said-once dialogue state and scene state are fully represented by the quest and `INFO` records, or whether they are rebuilt from plugin data.
12. **Actor-value array semantics.** Name the third player array and confirm whether it is damage, base value or current value. The 77-entry table itself is fixed.
13. **Screenshot requirements.** Confirm whether the game accepts a blank, zero-sized or non-square screenshot, and whether the dimensions must match the aspect-ratio rule.
14. **Header metadata consistency.** Determine whether level, status, location and playtime are purely display data or are validated against the player record on load.
15. **NVSE co-save coupling.** Decide whether OpenFNV fails closed when a `.fos` has a sibling `.nvse`, preserves the co-save untouched, or writes a new save name. The original target excludes extender state, but a modded user's save can still contain it.
16. **Missing-content policy.** Confirm the retail behaviour for a missing master, a missing plugin, and a plugin present under a different name. The reference has an ignore-missing-content path; the default must match the retail default.
17. **Console variants.** `.fxs` and `CON ` containers are out of scope, but record whether the PC reader can detect them and reject them cleanly.
18. **No-compression confirmation.** Confirm that no PC FNV save variant uses zlib or another compression scheme. The public FNV definitions have no compression field.

## Sources

[^xedit-fnv-saves]: TES5Edit, `wbDefinitionsFNVSaves.pas`, xEdit 4.1.5. <https://github.com/TES5Edit/TES5Edit/blob/dev-4.1.5/Core/wbDefinitionsFNVSaves.pas>

[^fnv-decomp]: `momusdigital/fnv_decomp`, public decompilation reconstruction, save/load subsystem. Read as reference material; behaviour is a hypothesis until the retail oracle confirms it. <https://github.com/momusdigital/fnv_decomp>

[^fos]: Fallout Wiki, "FOS file format". <https://fallout.wiki/wiki/FOS_file_format>

[^uesp-ob]: UESP, "Oblivion Mod:Save File Format". <https://en.uesp.net/wiki/Tes4Mod:Save_File_Format>

[^wrye]: Wrye Bash, `Mopy/bash/bosh/save_headers.py`, FNV and FO3 save-header parsers. <https://github.com/wrye-bash/wrye-bash/blob/dev/Mopy/bash/bosh/save_headers.py>

[^formid]: Fallout Wiki, "Form ID". <https://fallout.wiki/wiki/Form_ID>

[^fopdoc]: xEdit fopdoc, "Fallout: New Vegas Records". <https://tes5edit.github.io/fopdoc/FalloutNV/Records.html>

[^pcgaming]: PCGamingWiki, "Fallout: New Vegas", executable and save-location notes. <https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas>

[^geck-nvse]: GECK wiki, "Introduction to NVSE arrays". <https://geckwiki.com/index.php/Introduction_to_NVSE_arrays>

[^oracle]: OpenFNV, [parity rules](../parity/README.md) and [running the oracle](../parity/oracle-runs.md).

[^contrib]: OpenFNV, [contributing rules](../../CONTRIBUTING.md).

[^agents]: OpenFNV, [agent working rules](../agents/README.md).
