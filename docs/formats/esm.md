# ESM/ESP plugins

Fallout: New Vegas loads `FalloutNV.esm` and the official add-ons through the same plugin container. The reader indexes the record and group tree once and reads record payloads on demand. The code is in [`openfnv-formats-esm`](../../crates/openfnv-formats-esm/).

## Header record

A plugin starts with a `TES4` record. Records and groups share a 24-byte header:

| Offset |      Size | Field        |
| ------ | --------: | ------------ |
| 0x00   |         4 | signature    |
| 0x04   |         4 | data size    |
| 0x08   |         4 | record flags |
| 0x0c   |         4 | FormID       |
| 0x10   |         4 | revision     |
| 0x14   |         2 | form version |
| 0x16   |         2 | unknown      |
| 0x18   | data size | data         |

In the retail `FalloutNV.esm` the header record has data size 30, flags `0x1`, FormID 0, revision 0, form version 2 and unknown 0. The header data is a run of ordinary subrecords.

| Subrecord |     Size | Meaning                                                 |
| --------- | -------: | ------------------------------------------------------- |
| `HEDR`    |       12 | `f32` version, `u32` record count, `u32` next object ID |
| `CNAM`    | variable | author, NUL-terminated                                  |
| `SNAM`    | variable | description, NUL-terminated                             |
| `MAST`    | variable | one master filename, NUL-terminated                     |
| `DATA`    |        8 | `u64` file size for the preceding master                |

The retail header is version 1.34, record count 542,016, next object ID `0xff17ba48`, author `ipely`, and no masters. The record count includes groups: the file has 465,016 records and 77,000 groups.

A `DATA` subrecord without a preceding `MAST` is malformed and rejected. A `MAST` without `DATA` keeps a zero size and is not size-checked, matching the engine's parallel list walk. Every installed official add-on stores a zero master size; the engine only checks the size for non-master plugins, so vanilla data never trips the changed-master warning.

A plugin whose `HEDR` version exceeds 1.34 is rejected. The engine reports that the file is a higher version than the executable can load and aborts the load.

Flags interpreted by the reader:

|      Flag | Meaning                   |
| --------: | ------------------------- |
|     `0x1` | Master file               |
|    `0x80` | Localized plugin          |
| `0x40000` | Record data is compressed |

A localized plugin stores 32-bit string-table indices instead of inline strings. The reader rejects the localized flag until [the string-resolution work](https://github.com/harzowl/openfnv/issues/28) exists, so a localized plugin never produces plausible-looking garbage. A compressed `TES4` header is rejected as malformed: the header must be readable before the rest of the file can be indexed.

## Records

A record header uses the shared layout. The FormID in the file is file-local. Its high byte selects a position in the plugin's `MAST` list, or the plugin itself when it equals or exceeds the master count, matching the original header reader's fallback for an absent master pointer. The reader keeps the two halves as `PluginId` and `ObjectId`; `ObjectId` keeps only the low 24 bits. The `LoadOrder` type maps the high byte to the load-order index:

```rust
use openfnv::formats::esm::{FormId, LoadOrder, Plugin};

let plugin = Plugin::open("FalloutNV.esm")?;
let order = LoadOrder::new(vec!["FalloutNV.esm".to_string()])?;
let resolved = plugin.resolve(&order, FormId::from_raw(0x0000_0800))?;
assert_eq!(resolved.plugin_id().raw(), 0);
assert_eq!(resolved.object_id().raw(), 0x0000_0800);
```

The original engine rewrites the FormID while reading the header. The reader keeps it file-local and resolves it through the explicit load order, which keeps the file bytes authoritative and makes a missing master an error instead of a silent remap.

## Load order and plugin sets

A FileID is only meaningful in a load order. The position of a plugin in that order is its compile index, and the high byte of a resolved FormID is that index.

`PluginSet` opens several plugins in the order the caller supplies. It matches each plugin's `MAST` list against the loaded filenames case-insensitively and fails if a master is absent. It does not discover or sort plugins itself; `installed_plugin_paths` performs the retail directory scan, `.NAM` auto-enable check and file-list ordering before the set is opened.

```rust
use openfnv::formats::esm::{FormId, PluginSet};

let set = PluginSet::open(["FalloutNV.esm", "DeadMoney.esm"])?;
let addon = set.plugin("DeadMoney.esm").expect("add-on");

let master_owned = set.resolve("DeadMoney.esm", FormId::from_raw(0x0000_0800))?;
let addon_owned = set.resolve("DeadMoney.esm", FormId::from_raw(0x0100_0800))?;
```

Object IDs from 1 through `0x7ff` are reserved. A record with such an object ID always belongs to the base plugin, whatever its stored high byte says, so the reader clears the high byte before resolving it.

## Groups

A `GRUP` header is also 24 bytes, with different field meanings:

| Offset | Size | Field                             |
| ------ | ---: | --------------------------------- |
| 0x00   |    4 | signature `GRUP`                  |
| 0x04   |    4 | group size, including this header |
| 0x08   |    4 | label                             |
| 0x0c   |    4 | group type                        |
| 0x10   |    4 | revision                          |
| 0x14   |    2 | unknown                           |
| 0x16   |    2 | unknown                           |

The label is read through the group type:

| Type | Label                    | Meaning                             |
| ---: | ------------------------ | ----------------------------------- |
|    0 | four-character signature | Top-level group for one record type |
|    1 | `WRLD` FormID            | World children                      |
|    2 | `i32`                    | Interior cell block                 |
|    3 | `i32`                    | Interior cell sub-block             |
|    4 | two `i16` coordinates    | Exterior cell block                 |
|    5 | two `i16` coordinates    | Exterior cell sub-block             |
|    6 | `CELL` FormID            | Cell children container             |
|    7 | `DIAL` FormID            | Topic children                      |
|    8 | `CELL` FormID            | Persistent cell children            |
|    9 | `CELL` FormID            | Temporary cell children             |
|   10 | `CELL` FormID            | Visible-distant cell children       |

An exterior label packs X in the high 16 bits and Y in the low 16 bits, both signed. Retail blocks use both halves and negative coordinates, so the pair cannot be read as bytes. The label is a block coordinate, not an individual cell coordinate; use the cell's `XCLC` when an exact position is needed.

Groups nest. The reader records each group's depth and parent index, rejects a group smaller than its header, a group that runs past its parent, an unknown group type, and nesting deeper than 32 levels.

## Subrecords

A record body is a run of subrecords, each with a six-byte header:

| Offset |      Size | Field     |
| ------ | --------: | --------- |
| 0x00   |         4 | signature |
| 0x04   |         2 | data size |
| 0x06   | data size | data      |

An `XXXX` subrecord carries a `u32` extended size for the subrecord that follows. Its own size must be 4. The following subrecord's 16-bit size is then ignored; the extended value is authoritative. This lets a subrecord exceed the 65,535-byte limit of the 16-bit field.

## Typed records

`openfnv-data` turns the raw subrecords into the forms the world layer needs. The first slice covers the first-cell types:

| Record                                                                                                                 | Fields                                                                                                                                                                                                                                                                   |
| ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `STAT`                                                                                                                 | `EDID` editor ID, `MODL` model path                                                                                                                                                                                                                                      |
| `SCOL`                                                                                                                 | `EDID`, `MODL` model path, `ONAM`/`DATA` part placements                                                                                                                                                                                                                 |
| `MSTT`                                                                                                                 | `EDID`, `MODL` model path; the `DATA` flags are ignored                                                                                                                                                                                                                  |
| `DOOR`                                                                                                                 | `EDID`, `MODL` model path                                                                                                                                                                                                                                                |
| `ACTI`                                                                                                                 | `EDID`, `MODL` model path; shares the static component with doors and statics                                                                                                                                                                                            |
| `TACT`, `TERM`, `PWAT`, `TREE`                                                                                         | `EDID`, `MODL` model path and `OBND` bounds; share the static model component; `TREE` paths name SpeedTree `.spt` models                                                                                                                                                 |
| `WRLD`                                                                                                                 | `EDID`, `FULL`, `DATA` flags, `CNAM` climate, `INAM` image space, `WNAM` parent, `PNAM` parent flags, `NAMD` default land and water heights                                                                                                                              |
| `WTHR`                                                                                                                 | `EDID`, `NAM0` colour groups, `DNAM`/`CNAM`/`ANAM`/`BNAM` cloud textures, `ONAM`, `PNAM`, `LNAM`, `DATA`, `FNAM`, `HNAM`, `INAM`, `MODL`, `SNAM`                                                                                                                         |
| `CLMT`                                                                                                                 | `EDID`, `WLST` weather entries, `TNAM`, `FNAM`/`GNAM` sun textures, `MODL` night-sky model                                                                                                                                                                               |
| `GLOB`                                                                                                                 | `EDID`, `FNAM` type marker, `FLTV` value                                                                                                                                                                                                                                 |
| `CELL`                                                                                                                 | `EDID`, `FULL`, `DATA` flags, `XCLC` grid, `XCLL` interior lighting, `XCLR` region list, `XCCM` interior climate, `XCIM` image space, `XCLW` water height, `XOWN` owner and `XRNK` rank                                                                                  |
| `IMGS`                                                                                                                 | `EDID`, `DNAM` base image-space parameters                                                                                                                                                                                                                               |
| `IMAD`                                                                                                                 | `EDID`, `DNAM` header, `IAD` parameter rows, `TNAM` tint keys, `NAM3` fade keys                                                                                                                                                                                          |
| `REFR`, `ACHR`, `ACRE`                                                                                                 | `EDID`, `NAME` base form, `DATA` position and pitch/roll/yaw, `XSCL` scale, `XESP` enable parent, `XTEL` door link, `XSRF` special render flags, `XOWN` owner and `XRNK` rank                                                                                            |
| `LAND`                                                                                                                 | `DATA` presence flags, `VHGT` heights, `VNML` normals, `VCLR` colours, `BTXT`/`ATXT`/`VTXT` layers                                                                                                                                                                       |
| `LTEX`                                                                                                                 | `EDID`, `TNAM` texture set                                                                                                                                                                                                                                               |
| `TXST`                                                                                                                 | `EDID`, `TX00` diffuse path, `TX01` normal path                                                                                                                                                                                                                          |
| `SCPT`                                                                                                                 | `EDID`, `SCHR` header, `SCTX` source, `SCDA` compiled bytecode, `SLSD`/`SCVR` locals, `SCRO`/`SCRV` references                                                                                                                                                           |
| `QUST`                                                                                                                 | `EDID`, `FULL`, `SCRI` script, `DATA` flags, priority and script delay                                                                                                                                                                                                   |
| `ARMO`, `BOOK`, `CONT`, `INGR`, `MISC`, `WEAP`, `AMMO`, `KEYM`, `ALCH`, `NOTE`, `IMOD`, `CMNY`, `CCRD`, `LIGH`, `CHIP` | Inventory metadata in `EDID`, `FULL`, `DATA`, `ENIT`, `DNAM`, `BMDT`, `ETYP`, `DAT2` and `SCRI`, plus container `CNTO` stacks and `COED` ownership, rank and condition                                                                                                   |
| `FLST`                                                                                                                 | `EDID`, ordered `LNAM` form links resolved through the plugin load order                                                                                                                                                                                                 |
| `NPC_`, `CREA`                                                                                                         | `EDID`, `FULL`, `SCRI`, `ACBS` configuration, `DATA` health and SPECIAL, `DNAM` skills, `RNAM` race, `CNAM` class, `VTCK` voice, `INAM` death item, `TPLT` template, `SNAM` factions, `HNAM` hair, `ENAM` eyes, `HCLR` hair tint and `FGGS`/`FGGA`/`FGTS` FaceGen arrays |
| `FACT`                                                                                                                 | `EDID`, `FULL`, `DATA` flags, `XNAM` relations, `RNAM`/`MNAM`/`FNAM`/`INAM` rank entries                                                                                                                                                                                 |
| `RACE`                                                                                                                 | `EDID`, `FULL`, `DATA` flags, `VTCK` male and female voices, `NAM0`/`NAM1` head and body model and icon slots, `HNAM` hair list, `ENAM` eye-colour list and sex-specific `FGGS`/`FGGA`/`FGTS` FaceGen arrays                                                             |
| `HAIR`, `EYES`                                                                                                         | `EDID`, `FULL`, model or icon texture, `DATA` flags                                                                                                                                                                                                                      |
| `CLAS`                                                                                                                 | `EDID`, `FULL`, `DATA` tag skills, flags, services and training and `ATTR` SPECIAL attributes                                                                                                                                                                            |
| `PERK`                                                                                                                 | `EDID`, `FULL`, `DATA` trait, level, rank count and availability flags                                                                                                                                                                                                   |
| `VTYP`                                                                                                                 | `EDID`, `DNAM` default-dialog and female flags                                                                                                                                                                                                                           |

### Items and containers

Item records map to `ItemKind` families by signature and engine form type. `ARMO` and `WEAP` store value, maximum health and weight in `DATA`; armor `DNAM` stores the rating in hundredths and, when present, the damage threshold, while four-byte legacy payloads leave the threshold at zero; `BMDT` stores the biped slot mask and heavy, power-armor and non-playable flags, and weapon `DNAM` supplies the non-playable flag. `MISC`, `KEYM` and `IMOD` store value and weight; `BOOK` stores value and weight after its flags and skill; `AMMO` stores value in `DATA` and weight in `DAT2`; `INGR` and `ALCH` store weight in `DATA` and value in the first four bytes of `ENIT`, whose payload is eight or twenty bytes; `CONT` stores respawn flags and weight in the five-byte packed `DATA` layout; `CMNY` and `CCRD` store value; `LIGH` stores value and weight; `NOTE` keeps its data byte; and `CHIP` has no value or weight fields. `ETYP` supplies the equipment type when present.

A container's `CNTO` entries keep item FormID and signed count, and a following `COED` attaches optional owner FormID, global or rank word and condition fraction. The loader resolves contained item and owner links through the load order. `FLST` records keep their ordered `LNAM` entries with the same load-order resolution, and armor or weapon `BIPL` links resolve to their biped model lists. Scriptable item records keep an `SCRI` script FormID that the loader resolves.

`LVLI` records keep their chance-none byte or `LVLG` global, selection flags for all-below, per-item-count and use-all behavior, and ordered entries with level, item, count and optional `COED` extra data; the loader resolves each entry item, owner and chance global. `ARMA` provides display names for form-list children. For every item family, `MODL` supplies the general placed model path (the male biped model for armor), so placed clutter, containers, lights, ingestibles and weapons reuse the static model placement path.

### Actors and factions

`NPC_` and `CREA` records share a 24-byte `ACBS` block holding flags, fatigue, barter gold, level and calculation bounds, speed multiplier, karma, disposition and template flags. `NPC_` `DATA` stores base health followed by seven SPECIAL attribute bytes; `CREA` `DATA` stores creature type, signed health at offset four and SPECIAL attributes at offset ten. `DNAM` stores fourteen skill values and their offsets, and repeated `SNAM` entries store faction FormIDs with signed ranks. `NPC_` `RNAM` links a race form, while `CREA` `RNAM` stores its one-byte attack reach. The decoder also derives known base actor values such as health, fatigue, skills, SPECIAL attributes, karma and disposition, and resolves race, class, voice, death-item, template and faction links through the load order.

`FACT` records keep flags for hidden, evil and special-combat behavior, `XNAM` relations with a target faction, reaction modifier and fight reaction, and rank entries combining `RNAM`, `MNAM`, `FNAM` and `INAM`. `RACE` records keep playable and child flags plus male and female default voices from `VTCK`, indexed head and body model slots with optional `ICON` skin textures from `NAM0`/`NAM1`, selectable hair-style and eye-colour form lists from `HNAM`/`ENAM`, and separate male and female FaceGen shape and texture coordinate arrays from `FGGS`/`FGGA`/`FGTS`. `HAIR` records carry a mesh model path, preview icon and flags; `EYES` records carry an eye texture path and flags. Actor bases link their default hair style and eye colour through `HNAM` and `ENAM`, and keep their `HCLR` hair tint and FaceGen coordinate offsets from `FGGS`/`FGGA`/`FGTS`. `CLAS` records keep four tag skills, class and service flags, training fields and default SPECIAL attributes. `PERK` records keep trait, minimum level, rank count and availability flags from the four- or five-byte top-level `DATA`, ignoring effect-entry `DATA` payloads after `PRKE`. `VTYP` records keep default-dialog and female voice flags.

Display and editor strings are NUL-terminated UTF-8 or Windows-1252; invalid UTF-8 bytes map through the Windows-1252 code page. Lock data in `XLOC` uses the packed nine-byte prefix of level, key and flags; longer payloads also expose the broken-lock stage when present. Cell and placed-reference `XOWN` form links resolve through the load order, a zero owner link clears ownership, and `XRNK` stores the required faction rank with a zero default.

`IDLE` records carry an editor ID, model path from `MODL`, optional parent and previous-sibling links from `ANAM`, and playback metadata from `DATA`: animation group section, looping minimum and maximum counts, replay delay and flags. Retail records may supply a short six-byte `DATA` payload; the loader resolves `ANAM` links and the world indexes idles by form and editor ID.

`PACK` records carry a `PKDT` header, `PLDT` destination location, conditions from `CTDA`, optional schedule and target payloads, procedure bytes and idle selection metadata from `IDLF`, `IDLC`, `IDLT` and `IDLA`. A reference-typed `PLDT` resolves its location link through the load order. Package conditions use the shared condition decoder, which accepts both the 28-byte dialogue form and the 20-byte package form of `CTDA`. `NPC_` and `CREA` bases collect default package links from repeated `PKID` entries in record order. The session evaluates package conditions, moves actors toward location targets, turns them on `LookAt`, and exposes their active package and idle to the renderer.

Armor (`ARMO`) records store model collections numbered as `MODL`, `MOD2`, `MOD3`
and `MOD4`; the item decoder keeps the first collection path as the male biped model
and the third as the female biped model. Armor addon (`ARMA`) records decode their
matching `MODL` male and `MOD3` female biped models and `BMDT` biped slot mask.
Actor bases retain repeated
`CNTO` inventory stacks; the loader resolves their item links, and worn-equipment
selection expands each armor's `BIPL` addon list for gloves and other pieces while
skipping armor whose biped slots are already occupied. The first renderable weapon in
the inventory contributes its `MODL` model attached to the skeleton `Weapon` bone.

Furniture (`FURN`) records decode their display name, `MODL` model path, `OBND`
bounds, raw `MNAM` marker flags and optional `SCRI` script link. Their models join
static scene placement and collision, and their decoded base records identify
furniture references targeted by AI packages.

Static-model object records decode `OBND` into local minimum and maximum bounds.
Placed references decode the 32-byte `XPRM` collision primitive layout into its box
or sphere half extents and type word; opening trigger containment uses those
primitives first and the base object bounds as a fallback. Any placed reference
whose base form resolves a renderable NIF model path contributes that model to scene
and collision placement; static collections expand their parts and actor bases use
their race parts instead. `TREE` records place their decoded SpeedTree `.spt` path; NIF consumers
skip non-NIF models until #30.

### Landscape

A cell's `LAND` record stores a 33 by 33 sample grid at 128-unit spacing. `VHGT` is 1096 bytes: a base height, 1089 signed deltas and three unused bytes. Each sample is the previous height plus its delta, and a row starts from its own west sample rather than the previous row's east sample. The reconstructed value is truncated and multiplied by eight to give world units. Goodsprings (`0x000db00e`) runs from 8112 to 8776 and its south-west corner is 8344, matching the placed references around it.

A `SCOL` collection places `STAT` parts relative to the reference. Each `ONAM` names a part and the following `DATA` holds one or more placements: position, rotation and, for the 28-byte form, uniform scale. Every placement is kept; the first one is not representative.

### Weather

A `WTHR` record's `NAM0` holds ten colour groups of six time slots: sunrise, day, sunset, night, high noon and midnight. Groups 0, 1, 2, 3, 4, 5, 6, 7, 8 and 9 are the sky upper, fog, clouds lower, ambient light, sunlight, sun disc, stars, sky lower, horizon and clouds upper colours. Some records store the older four-slot layout in a 160-byte `NAM0`; the reader widens it and leaves the high-noon and midnight slots at zero, as the engine does.

An `IMGS` record holds its base image-space parameters in `DNAM`: 152 bytes containing fifteen first values, three second, three third, four fourth, twelve colour and alpha values, and four bytes of shader flags. Shorter records follow the retail loader: the first fourteen floats are copied, the fifteenth is set to one, and the remaining bytes are shifted one float later.

An `IMAD` record holds a 244-byte `DNAM` header with the override flag at byte 0 and duration from bytes 4 to 7, then twenty-one rows by two columns of float tracks. Each `IAD` signature stores the row in its low six bits and the column in bit 6; a missing track defaults to one in the multiplier column and zero in the additive column. `TNAM` and `NAM3` hold tint and fade colour keys as 20-byte time/RGBA entries, defaulting to transparent white.

`DNAM`, `CNAM`, `ANAM` and `BNAM` hold the four cloud-layer texture paths. `LNAM` is the number of active cloud layers, 3 when absent, and `ONAM` is four raw scroll-speed bytes. `PNAM` holds four layers by six time slots of RGBA cloud colours in 96 bytes; 64-byte records use the older four-slot layout, which the reader widens. `DATA` keeps all 15 bytes: the first is wind speed and byte 4 is sun glare; a legacy 12-byte `DATA` fills the trailing three bytes with `255`.

`FNAM` holds the exterior day and night fog distances and powers. `HNAM` holds fourteen little-endian HDR parameters in file order. `MODL` is the precipitation model path, `INAM` holds two legacy 152-byte image-space parameter blocks, and each 8-byte `SNAM` entry holds a sound FormID and category. Loose weather paths are relative to `Data\Textures`.

A `CLMT` record's `WLST` is a run of 12-byte entries: weather FormID, static chance weight and an optional global FormID. Entries are prepended, then stably sorted by descending static chance weight, so equal weights keep reverse file order. A non-empty `WLST` replaces an earlier list while an empty one leaves it untouched. The same rules apply to a region's `RDWT`. When the global is present its value replaces the static weight; a zero weight skips the entry.

`TNAM` stores six bytes: sunrise begin and end, sunset begin and end in 10-minute units, weather volatility and moon settings. `FNAM` and `GNAM` are the sun-disc and sun-glare texture paths and `MODL` is the night-sky model, `Sky\Stars.nif` in `NVDefaultClimate`. `NVDefaultClimate` stores 36, 48, 108 and 120, or 6:00, 8:00, 18:00 and 20:00.

### Activators, scripts and quests

An `ACTI` record uses the same `EDID` and `MODL` fields as a static; the typed layer exposes it with `RecordKind::Activator` so the renderer can treat script-enabled activators as weather precipitation roots.

An `SCPT` record carries a 20-byte `SCHR` header, optional `SCTX` source text, `SCDA` compiled bytecode, local variable templates from `SLSD`/`SCVR` and referenced-object entries from `SCRO`/`SCRV`. `SCHR` stores the variable count, referenced-object count, compiled size and last local variable ID as four little-endian words, followed by quest, magic-effect and compiled flag bytes. Each `SLSD` is 24 bytes: local variable ID, padding, an `f64` initial value at offset 8 and a string flag at byte 16; a following `SCVR` names that local. `SCRO` holds a 32-bit form ID and `SCRV` holds a 32-bit local variable ID. Source text is decoded lossily for diagnostics; a missing `SCHR` is an error.

A `QUST` record carries `EDID`, `FULL`, an `SCRI` script form and a `DATA` block whose first byte holds flags (bit `0x01` starts the quest enabled), second byte holds priority and bytes 4 through 7 hold the script delay as an `f32`. The loader resolves the script link and stores the quest for the script scheduler.

Scriptable base records (`DOOR`, `ACTI`, item records, `NPC_` and `CREA`) also carry an `SCRI` script FormID. The loader resolves it and the world exposes the attachment for the base form and any placed reference that inherits it. Reference and item script locals start from the script's `SLSD` templates and stay separate per reference and per inventory stack; `ShowVars` prints them in that order before the global fallback.

A worldspace's `CNAM` names its climate. `FalloutNV.esm` gives `WastelandNV` the `NVDefaultClimate` climate, whose first entry is `NVWastelandClearNight` gated by the zero-valued `VNig` global, so the first eligible weather is `NVWastelandClear`.

`GLOB` records store a one-byte `FNAM` type marker (`s` short, `l` long, `f` float) and their value in `FLTV`. The climate picker reads that value as the entry weight, the session reads `TimeScale` from the same table (30 game minutes per real minute in retail), and `ShowVars` uses the type marker to format global listings.

`HeightGrid::sample` interpolates bilinearly inside the cell, clamping at the outer samples and rejecting points outside `0..4096`. This is the height used by spawn fallbacks and terrain physics.

`VNML` and `VCLR` hold 1089 entries of three bytes. Normals are signed bytes divided by 127 and normalised; colours are unsigned RGB with an opaque alpha. A landscape texture is an `LTEX` record whose `TNAM` points at a `TXST` texture set; `TX00` holds the diffuse path relative to `Data\Textures`. Goodsprings' first base layer is `LTEX 0x00038a28` (`LRockCanyonRubbleDirt01`), whose set names `Landscape\RockCanyonRubbleDirt01.dds` and its normal.

`BTXT` and `ATXT` are eight bytes: a form ID, a quadrant byte and, for `ATXT`, the layer number at offset 6. Layer numbers above five clamp to five. Each `ATXT` is followed by its `VTXT` payload, eight bytes per sparse weight: a vertex index in the quadrant's 17 by 17 grid, two reserved bytes and an `f32` opacity. An opacity above one is treated as a percentage and divided by 100 on load. A missing `BTXT` base for a quadrant and an `ATXT` form ID of zero select the engine default landscape diffuse texture `Landscape\DirtWasteland01.dds`. Quadrants are numbered south-west, south-east, north-west, north-east.

A reference's `XESP` carries a parent reference FormID, a flags byte and three padding bytes. The reference follows its parent's enabled state, or takes the opposite state when bit 0 of the flags byte is set; an enable parent overrides the record header's initially-disabled flag. The record header flag `0x800` marks a reference as initially disabled when no enable parent applies. `Reference` stores both values so the renderer and collision builder see the same loaded state.

`XSRF` is a 32-bit reference special-render flags word. Bit `0x2` marks a region imposter, a distant proxy shown only while its reference appears in the imposter list of an active region. A region imposter data entry is an `RDAT` of type 8 followed by `RDID`, a run of 4-byte reference FormIDs.

A load door's `REFR` carries a 32-byte `XTEL`: the linked door FormID, the destination position, the destination rotation and a flag byte. The linked reference's parent cell is the destination cell, so interior cells need no landscape or grid.

An interior `CELL` carries `XCLL`: ambient, directional and fog colours, fog near/far, directional rotation XY and Z, directional fade, fog clip distance and fog power. Retail files store 40 bytes; the save path appends a trailing value for 44. An interior cell with `DATA` flag `0x80` behaves like an exterior and may carry a climate in `XCCM`.

`DATA` bit `0x2` marks a water surface; exterior cells set it and interiors opt in. `XCLW` holds the cell water height, with `FLT_MAX` inheriting the worldspace `NAMD` default water height (the second float of the default land and water pair; zero when absent).

An exterior `CELL` carries `XCLR`, a list of 4-byte region FormIDs in file order. The engine prepends each region to the cell's region list, so region and weather selection walks the list in reverse.

A region weather entry is an `RDAT` of type 3 followed by its `RDWT` weather list. Byte 4 of the `RDAT` is the override flag and byte 5 is the priority; higher priority wins among entries with the same override state.

Rotations use one `Rotation` value: pitch around X, roll around Y and yaw around Z, all in radians. The original `NiMatrix3::FromEulerAnglesXYZ` builds clockwise axis matrices and composes them X, then Y, then Z; the reference transform follows the same order.

The decoders are partial: subrecords outside the table are ignored until their layer lands. A deleted record flag is exposed so the world layer can skip removed references. The facade path is `openfnv::data`. The loader that feeds the runtime world is `openfnv::loader`; see [plugin loading](../design/plugin-loading.md).

## Compression

A record with flag `0x40000` stores a `u32` uncompressed size followed by a zlib stream. The four-byte prefix is included in the record's data size. The reader caps the output at the declared size plus one byte, so a stream that expands to more or less than declared is an error.

Retail data contains 33,179 compressed records. Every one inflates except a single `LAND` record whose Adler-32 trailer is corrupt; its deflate payload is valid and produces exactly the declared size. The original engine treats a zlib stream error as a failed decompression, so the reader rejects it too. The audit is an ignored real-data test, not a fallback path.

## Limits

- Group nesting stops at 32 levels; a deeper tree is rejected with `NestingTooDeep` before its children are indexed.
- A compressed record declares at most 64 MiB of output. A larger declared size is rejected with `DecompressedSizeMismatch` before the zlib decoder starts, so a tiny compressed record cannot inflate into an unbounded allocation.
- `Plugin::open_header` checks the `TES4` data size against the file length before allocating the header buffer.
- Record, group, subrecord and `XXXX` extended sizes are checked against the containing bytes before any payload copy or index entry is added.

## Reader

```rust
use openfnv::formats::esm::Plugin;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plugin = Plugin::open("FalloutNV.esm")?;
    let header = plugin.header();

    for info in plugin.records() {
        for subrecord in plugin.subrecords(info)? {
            let _data = subrecord.data();
        }
    }

    let _masters = &header.masters;
    let _groups = plugin.groups();
    Ok(())
}
```

## Tests

- Typed record tests cover the decoded first-cell fields, missing required subrecords, wrong sizes and invalid text.
- Synthetic plugins cover the retail header values, the version gate, master lists, record and group indexing, nested groups, every group label layout, subrecords, `XXXX` extended sizes, compressed records, bad compressed sizes, load-order resolution, reserved object IDs, plugin-set linking, case-insensitive master names and malformed containers.
- Hardening tests cover truncated record and group boundaries, the nesting-depth limit, absurd subrecord and compressed sizes, `open_header` file-length checks, subrecord round-tripping and seeded byte mutations.
- The real-plugin tests assert the retail header, the record-plus-group count, a decompressed record and a base-plus-add-on plugin set. They run only when `OPENFNV_GAME_DATA_DIR` points at a legally owned installation. No game data is committed.
- The ignored real-data audit inflates every compressed record and records the one corrupt trailer.
