# Retail formats, load order and DLC mounting

Research ticket #172. The inventory of retail data formats and official content that full parity has to cover, plus the load-order, archive and mounting rules that decide which bytes win.

This page is an inventory and a boundary. Byte layouts and parser edge cases stay in [docs/formats/](../formats/); accepted architecture stays in [docs/adr/](../adr/); acceptance stays in [acceptance.md](acceptance.md); runtime ordering stays in [runtime.md](runtime.md). This page links to those homes instead of copying them.

## Tags

- `[documented]` — owned by public GECK, format, platform or editor documentation.
- `[observed]` — read from a retail PC installation or reproduced in the original game. Counts come from one retail 1.4.0.525 install and vary with edition and locale.
- `[hypothesis]` — unconfirmed and tracked. It is not an acceptance fact.

No retail data path, original asset or implementation code is recorded here.

## Answer

A complete retail PC install has ten official masters, twenty-two BSA archives, and these runtime asset families: plugin records, NIF geometry, KF animation, DDS textures, SPT trees, FNT font atlases, OGG/WAV/MP3 audio, LIP lip sync, XML menus, FaceGen morphs, LOD settings, shader packages and one Bink movie.

The base master contains every record signature the DLCs use. The DLCs add forms, cells, dialogue, assets and subrecord variants, not new record signatures. Full parity therefore needs one complete record schema plus the DLC content and the non-ESM asset formats. The hard formats are SPT, FNT/TEX, LIP, XML menus, shader packages and Bink; each is either undocumented or proprietary.

Load order is not `Plugins.txt` order. Fallout 3 and New Vegas order active plugins by the master flag, then by file modification time, with masters moved before their dependents. `Plugins.txt`, `sTestFile1..10` and `.nam` files decide which plugins are active, not where they sit. Archives are the opposite of plugins: the first archive that has a path wins, and loose files win when older-file invalidation is on.

## Official content set

The shipped PC content is ten master-flagged plugins. Each is an `.esm` with the master flag set; the extension is not the authority.

| Plugin | Content | Archives in the retail install |
| --- | --- | --- |
| `FalloutNV.esm` | Base game. No masters. | Six base archives listed below |
| `DeadMoney.esm` | Story add-on, level cap +5 | `DeadMoney - Main.bsa`, `DeadMoney - Sounds.bsa` |
| `HonestHearts.esm` | Story add-on, level cap +5 | `HonestHearts - Main.bsa`, `HonestHearts - Sounds.bsa` |
| `OldWorldBlues.esm` | Story add-on, level cap +5 | `OldWorldBlues - Main.bsa`, `OldWorldBlues - Sounds.bsa` |
| `LonesomeRoad.esm` | Story add-on, level cap +5 | `LonesomeRoad - Main.bsa`, `LonesomeRoad - Sounds.bsa` |
| `GunRunnersArsenal.esm` | Item pack: weapons, ammo, mods, challenges, perk | `GunRunnersArsenal - Main.bsa`, `GunRunnersArsenal - Sounds.bsa` |
| `CaravanPack.esm` | Pre-order pack, later part of Courier's Stash | `CaravanPack - Main.bsa` |
| `ClassicPack.esm` | Pre-order pack, later part of Courier's Stash | `ClassicPack - Main.bsa` |
| `MercenaryPack.esm` | Pre-order pack, later part of Courier's Stash | `MercenaryPack - Main.bsa` |
| `TribalPack.esm` | Pre-order pack, later part of Courier's Stash | `TribalPack - Main.bsa` |

`[observed]` All ten plugins are present, master-flagged, and each add-on master lists only `FalloutNV.esm` as its master. `[documented]` Dead Money, Honest Hearts, Old World Blues and Lonesome Road are the four story add-ons; Gun Runners' Arsenal and Courier's Stash are item packs. Courier's Stash is the compilation of the four pre-order packs; the four packs remain separate plugins, and there is no single `CourierStash.esm` in the retail install.

`[observed]` The base install also has `Update.bsa`, `Fallout - Invalidation.bsa`, and one `.nam` per official add-on. The `.nam` files are present for all ten masters except the base master.

### Base archives

`[documented]` The shipped `Fallout_default.ini` `[Archive]` section names six base archives:

```text
Fallout - Textures.bsa
Fallout - Textures2.bsa
Fallout - Meshes.bsa
Fallout - Voices1.bsa
Fallout - Sound.bsa
Fallout - Misc.bsa
```

`[observed]` The same install also contains `Fallout - Invalidation.bsa` and `Update.bsa`. Neither is in the shipped `SArchiveList`. The GECK documentation shows a slightly different default list, including `Fallout - Invalidation.bsa` and `Fallout - Meshes2.bsa`, so the list is configuration, not a constant. Do not hard-code either list.

`[observed]` All official archives are BSA version `0x68` (104). The base texture archives use embedded names (`0x100`); the mesh archive is compressed by default; the sound and voice archives are uncompressed. The add-on `- Main.bsa` files are uncompressed; the `- Sounds.bsa` files are the audio archives. Audio must be uncompressed to stream, as the GECK BSA page states.

### `.nam`, Courier's Stash and the recommended order

`[documented]` A `<plugin>.nam` file contains the DLC's common name and causes the GECK to load the DLC even when it is not checked in the editor's file list. `[hypothesis]` The retail executable uses the same `.nam` presence as an activation path; the GECK statement is the only public statement found, and the runtime path is not confirmed.

`[documented]` Courier's Stash collects the four pre-order item packs. Each pack is installed as its own master and archive. The retail install confirms the four separate plugins and no combined Courier's Stash master.

`[hypothesis]` The common community order is base, four story add-ons, Gun Runners' Arsenal, then the four pre-order packs. That is a convention for conflict avoidance, not an engine rule. The engine only enforces the master flag, master-before-dependent and the time order described below.

### Loading sequence

A full retail load has to reproduce this sequence:

1. Discover `.esm` and `.esp` files in the data directory.
2. Read each header to learn the master flag, masters, version and record count.
3. Build the ordered file list: master-flagged files before non-master files, then by modification time, then move any master before its dependents.
4. Build the active set from `sTestFile1..10`, `Plugins.txt`, and `.nam` auto-activation.
5. Assign the 8-bit compile index in load order.
6. Mount the configured archives, then each active plugin's associated archives.
7. Compile records in load order. Resolve file-local FormIDs. Later definitions of the same global FormID win.
8. Resolve assets through the archive source. Earlier archives win; loose files can override.

Steps 3, 4, 6 and 7 are the parity-sensitive ones. Each is discussed below.

## File-format inventory

Counts are from one retail install and are rounded where the exact number is noise. They show scale, not a coverage claim.

| Class | Extensions | Observed | Format home / notes |
| --- | --- | --- | --- |
| Plugin records | `.esm`, `.esp` | 10 | [ESM container](../formats/esm-container.md), [cell records](../formats/cell-records.md) |
| Archives | `.bsa` | 22 | [BSA and paths](../formats/bsa-paths.md) |
| Meshes | `.nif` | about 20,700 | [NIF geometry](../formats/nif-geometry.md), [NIF collision](../formats/nif-collision.md) |
| Animation | `.kf` | about 5,000 | New below; NIF container plus controller sequences |
| Pose arrays | `.psa` | 14 | NIF `bhkPoseArray` payload used for ragdoll death poses |
| Textures | `.dds` | about 26,900 | [DDS textures](../formats/dds-textures.md) |
| Font atlases | `.fnt`, `.tex` | 9 `.fnt`, 9 `.tex` | New below; `.tex` is the font atlas, `.dds` also present |
| UI atlas index | `.tai` | 1 | New below; interface texture atlas index |
| SpeedTree | `.spt` | 10 | New below; procedural tree parameters, not a mesh |
| LOD settings | `.dlodsettings` | 25 | New below; per-worldspace distant LOD descriptor |
| Landscape LOD data | `.dat` | 6 | New below; `lsdata` blobs in the misc archive; layout unconfirmed |
| Shader packages | `.sdp` | 16 loose | New below; D3D9 shader bytecode packages |
| Video | `.bik` | 1 loose | New below; Bink intro movie |
| Voice | `.ogg`, `.lip` | about 63,600 `.ogg`, 60,700 `.lip` | New below; voice plus lip sync |
| Sound effects | `.wav` | about 4,600 | New below; PCM effects and a few voice copies |
| Music | `.mp3`, `.ogg` | 5 `.mp3` in archives, many loose `.mp3`/`.ogg` | New below; BSA MP3 playback is restricted |
| Menus | `.xml` | 120 | New below; tile-based UI definitions |
| FaceGen | `.egm`, `.egt`, `.tri`, `.ctl` | 275, 36, 49, 1 | New below; morphs and control data |
| Text/config | `.txt`, `.ini`, `.nam` | 32 `.txt` | New below; `Plugins.txt`, `Fallout.ini`, `Fallout_default.ini` |
| Source art | `.psd` | 2 | Present in a texture archive; not a runtime path |

### ESM and ESP records

`[documented]` The record grammar is the [ESM container page](../formats/esm-container.md): 24-byte record and group headers, nested groups, 6-byte subrecord headers with `XXXX` extended sizes, per-record zlib compression, file-local FormIDs, master remapping and optional localized string tables. Do not restate that parser here.

`[observed]` The ten official masters contain 107 distinct record signatures. All 107 occur in `FalloutNV.esm`; the add-ons introduce no new signature. They do introduce new forms, new cells, new dialogue, new subrecord variants and new assets. A base-game-complete schema is therefore the right starting point, but it is not sufficient: the add-ons exercise variants the base does not.

`[observed]` All ten group types 0–9 occur. Type 10 (visible-distant children) is documented by the format but did not occur in the ten official masters.

A practical record inventory, by domain:

| Domain | Representative signatures |
| --- | --- |
| World and cells | `WRLD`, `CELL`, `LAND`, `REFR`, `NAVM`, `NAVI`, `REGN`, `ECZN`, `LGTM`, `IMGS`, `IMAD` |
| Static and landscape art | `STAT`, `MSTT`, `SCOL`, `TREE`, `GRAS`, `LTEX`, `TXST` |
| Actors and appearance | `NPC_`, `CREA`, `RACE`, `HDPT`, `HAIR`, `EYES`, `CLAS`, `FACT`, `VTYP` |
| Items and crafting | `ARMO`, `ARMA`, `WEAP`, `AMMO`, `MISC`, `ALCH`, `INGR`, `BOOK`, `KEYM`, `NOTE`, `CONT`, `COBJ`, `FLST`, `IMOD`, `RCPE`, `CHAL` |
| Quests, dialogue and packages | `QUST`, `DIAL`, `INFO`, `SCEN`, `PACK`, `IDLE`, `ANIO` |
| Scripts, effects and settings | `SCPT`, `GMST`, `GLOB`, `PERK`, `MGEF`, `SPEL`, `ENCH`, `AVIF` |
| Audio and messages | `SOUN`, `MUSC`, `MESG`, `LSCR`, `MICN` |
| Combat effects | `PROJ`, `EXPL`, `BPTD`, `AMEF`, `DEBR`, `EFSH`, `IPCT`, `IPDS` |

`[documented]` fopdoc owns the full signature and subrecord list for Fallout: New Vegas. Use it as the schema source; do not copy its pages into this repository.

### Compression

| Payload | Compression | Source |
| --- | --- | --- |
| ESM record data | zlib stream after a `u32` uncompressed size; flag `0x00040000` | [ESM container](../formats/esm-container.md) |
| BSA entry | zlib; archive default plus per-file toggle | [BSA and paths](../formats/bsa-paths.md) |
| DDS | BC1/BC2/BC3 block compression, not zlib | [DDS textures](../formats/dds-textures.md) |
| LIP | Custom zero-run encoding, not zlib | `[hypothesis]`; no public Bethesda specification |
| NIF, KF, SPT, SDP | No outer compression; internal data only | `[documented]` for NIF/KF; `[hypothesis]` for SPT/SDP |
| Bink | Bink video and Bink audio codecs | `[documented]` format identity; decoder details proprietary |
| OGG, MP3, WAV | Vorbis, MPEG audio, PCM | `[documented]` |

### Masters and FormIDs

`[documented]` A FormID is a `u32`; the top byte is a file-local master index and the low 24 bits are the object ID. Inside a plugin, `0` is the first `MAST`, `n-1` is the last master, and `n` is the plugin itself. The engine rewrites the top byte to the load-order slot when it loads the record. The full rule is on the [ESM container page](../formats/esm-container.md#formids-and-masters).

`[observed]` `FalloutNV.esm` has no masters and its own records use top byte `0`. Every add-on master has exactly one master, `FalloutNV.esm`, so its own records use top byte `1` and its base-game references use `0`.

`[observed]` The four pre-order packs are an exception: their records use top byte `0`, space owned by `FalloutNV.esm`, even though those FormIDs do not exist in the base master. The shipped data therefore declares new forms in another plugin's ID space. `[hypothesis]` The engine's ownership rule for that case is not public; confirm it before treating it as a general compatibility rule.

`[observed]` `GunRunnersArsenal.esm` has records in `0`, records in `1`, and one record with top byte `2` although it has only one master. `[hypothesis]` The original engine treats the out-of-range index as the plugin's own; that behaviour needs a runtime or independent-reader check before it becomes a compatibility rule.

`[documented]` Do not widen FormIDs. A 64-bit engine can still store a 32-bit FormID and an 8-bit compile index. The 255-file ceiling and the `FF` dynamic range are part of the data model; see [runtime.md](runtime.md#64-bit-hazards).

### KF animation

`[documented]` A `.kf` file uses the same Gamebryo container header as a NIF: version `20.2.0.7`, user version `11`, Bethesda stream version `34`, block table, string table and footer. Most retail KFs use that version; a few older exports exist and the loader should not reject them solely on the stream version. The root block is `NiControllerSequence`. It names the sequence, lists controlled blocks, and stores weight, cycle type, frequency, start and stop times, and an accumulation root.

`[documented]` Each controlled block names a target node, a controller type and an interpolator. Transform interpolators hold keyframe data; text keys mark events such as sounds and weapon hits. The GECK Animation Tab documents the same practical facts and states that Bethesda has not released a KF specification; the public NIF schema documents the blocks.

`[observed]` The retail install has about 5,000 `.kf` files across the base mesh archive, the add-on main archives and `Update.bsa`. Animation is not optional for full parity: actors, idle objects, doors, weapons and idles all use it. The first slice can skip it; full parity cannot.

### SPT trees

`[documented]` `.spt` is the SpeedTree tree format. The GECK BSA page lists it as a supported asset type, and the Fallout Wiki identifies SpeedTree as the vegetation system used by Fallout 3 and New Vegas.

`[observed]` The retail install has ten `.spt` files, all in the base mesh archive under `trees`, with the corresponding `TREE` records carrying seeds, tree data and billboard dimensions.

`[hypothesis]` An `.spt` is a procedural parameter set, not a vertex mesh. The file layout is not publicly specified by Bethesda or SpeedTree, and the generation algorithm belongs to the SpeedTree runtime. Full visual parity therefore needs either a compatible SpeedTree implementation or a deliberate substitute, and a substitute is a known difference, not parity. This is the largest asset-format risk in the inventory.

### DDS textures

`[documented]` The runtime path is the [DDS texture page](../formats/dds-textures.md): DXT1/BC1, DXT3/BC2 and DXT5/BC3 plus uncompressed layouts, D3D9-era headers only, full mip chains, cube maps for environment slots, and sRGB/linear use decided by the material slot rather than the file.

`[observed]` The retail install has about 26,900 `.dds` files. The count includes UI, fonts, terrain, statics, actors and effects. Do not infer a texture's role from its name alone; the material slot owns that decision.

### FNT fonts and font atlases

`[documented]` Fallout: New Vegas UI fonts are `.fnt` files named by `[Fonts]` in `Fallout_default.ini` / `Fallout.ini`: `sFontFile_1` through `sFontFile_9`. The shipped config names `Textures\Fonts\Glow_Monofonto_Large.fnt`, `Monofonto_Large.fnt`, and the rest; `sFontFile_9` is `NVFont_Test.fnt` in the retail config. XML text elements select a font by that numeric slot.

`[observed]` The retail install has nine `.fnt` files and nine matching `.tex` atlas files, plus `.dds` companions. The font atlas is a separate texture, not embedded in the `.fnt`.

`[hypothesis]` The `.fnt` and `.tex` binary layouts are undocumented. They need an oracle-backed reader or a deliberate substitute. A missing or wrong font changes every menu and subtitle, so this is a parity-visible format even though it is small.

### UI XML and atlas index

`[documented]` The interface is built from XML menu files under `menus\` in the data archives. Files under `menus\prefabs\` are reusable pieces; `globals.xml` holds shared constants; individual menu files define menus such as the HUD, inventory, barter, dialogue and Pip-Boy. Text elements reference the `[Fonts]` slot, and image elements reference interface textures.

`[observed]` The retail install has 120 `.xml` files, all in the misc archive, plus one `interfaceshared.tai` atlas index. No `.swf` file was found in the official archives; this game's interface is the old XML tile system, not Scaleform.

`[hypothesis]` The shipped XML is not strict XML: it uses undeclared entities, fragments, includes, repeated or mismatched tags, and a small expression/templating language. The engine's own parser is lenient in ways that are not publicly specified. A strict XML parser will reject valid retail files. Reproducing the menu language and its operators is a full-parity requirement, not a one-file parser.

### Voice, sound and music

`[documented]` Voice assets live under `Sound\Voice\<plugin>\<voicetype>\` and are `.ogg` files with a same-named `.lip` companion. Fallout: New Vegas voice OGG is 24 kHz, mono, variable bit rate, average about 64 kbps. The GECK Facial Animation page documents the directory shape and the OGG format.

`[documented]` Sound effects are normally `.wav`; music can be `.wav`, `.ogg` or `.mp3`. MP3 inside a BSA does not work in Fallout: New Vegas, so official streamed music is loose or OGG. Audio in a compressed BSA will not stream; audio archives must be uncompressed.

`[observed]` The retail install has about 63,600 `.ogg`, 60,700 `.lip`, 4,600 `.wav`, and five `.mp3` files inside archives, plus a large loose `Music` tree. The add-on `- Main.bsa` files also contain voice OGG and LIP files; the `- Sounds.bsa` files carry effects and music.

`[hypothesis]` The `.lip` layout is not publicly documented by Bethesda. The observed shape is a small header followed by a zero-run-compressed stream of per-frame weights, with a fixed number of phoneme and modifier channels per frame. The exact header fields, channel semantics and timing rule need an oracle check before they are acceptance facts.

### FaceGen

`[documented]` FaceGen data uses `.ctl` (controls and densities), `.egm` (geometry morph modes), `.egt` (texture morph modes) and `.tri` (base mesh with morphs). The FaceGen SDK manual publishes the EGM, EGT and TRI layouts; the GECK TRI page documents the role of `.tri` in facial animation.

`[observed]` The retail install has 275 `.egm`, 36 `.egt`, 49 `.tri` and one `.ctl` in the mesh or dialog archives. Actors are assembled at runtime from a base head, the race and NPC FaceGen coefficients, and these morph files.

### LOD settings, pose arrays and landscape LOD data

`[documented]` `.dlodsettings` is the Fallout 3/New Vegas per-worldspace distant LOD descriptor. Public LOD tooling states that it holds the south-west origin cell and the LOD lattice needed to align generated terrain and object LOD. The exact field layout is not documented by Bethesda.

`[documented]` `.psa` is a NIF `bhkPoseArray` payload used for ragdoll death poses. The NIF schema documents the block; the extension is the file naming convention.

`[observed]` Six `.dat` files sit under `lsdata` in the misc archive. `[hypothesis]` They are landscape LOD data. Their layout is not documented here and is not yet a parity claim.

### Shader packages

`[documented]` `Data\Shaders\shaderpackage*.sdp` are the renderer's shader packages. Community tooling describes them as D3D9 shader bytecode with a small package header; the renderer selects a package and uses its vertex and pixel shaders. Bethesda does not publish the package layout.

`[observed]` The retail install has 16 `.sdp` files, numbered 002–019 with gaps.

`[hypothesis]` The package header and shader records are not officially specified. A modern renderer can reimplement the shading model, but that is a known difference until the original shader behaviour is reproduced or the bytecode is consumed. Do not put the bytecode layout in a parser contract without an oracle check.

### Bink video

`[documented]` Fallout: New Vegas uses Bink video. The retail install has one loose movie, the new-game intro `FNVIntro.bik`, played by the opening quest. Bink is a proprietary RAD Game Tools format; `.bik` and `.bk2` are the extensions.

`[hypothesis]` Public tooling identifies the intro as Bink 1; confirm the revision before implementing a decoder. Full parity needs a matching decoder or a licensed player. The intro is the only shipped movie, so the parity scope can treat a missing movie as a known difference, but the format remains part of the retail inventory. A decoder must match the original's frame and audio output; a generic video player is not enough.

## Load order

### Engine rule

`[documented]` The GECK Data Files page states the load rules:

- master-flagged files load before non-master files;
- a plugin's masters load before the plugin;
- within each group, files load by modified date.

`[hypothesis]` The usual direction is oldest first, with equal timestamps resolved by name or discovery order. The public page does not spell out the tie rule.

`[documented]` The extension is not the authority. A `.esp` can be master-flagged and an `.esm` can be a normal plugin; the `TES4` header flag decides. The public LOOT documentation likewise says Fallout 3 and New Vegas order by plugin timestamps.

`[observed]` In the retail install, every add-on is master-flagged and lists `FalloutNV.esm` as its only master. No add-on depends on another add-on. The load order still matters because the compile index is the top byte of every FormID and because later plugins override earlier definitions.

### `Plugins.txt`

`[documented]` Fallout: New Vegas reads its active plugin list from `%LOCALAPPDATA%\FalloutNV\plugins.txt`. In this engine the file lists active plugin names; it does not define the order. The order is the timestamp order above.

`[hypothesis]` The exact line parser is not public. The likely rules are: plain file names, case-insensitive; blank lines and `#` comments skipped; whitespace and line endings not otherwise normalised; a name not present in the data directory skipped or reported. Confirm these details against the retail runtime before relying on them.

`[documented]` `[General] sTestFile1` through `sTestFile10` in `Fallout_default.ini` are a second activation path. The shipped default sets `sTestFile1=FalloutNV.esm` and leaves the rest empty.

`[documented]` A `<plugin>.nam` file is a third activation path in the GECK. `[hypothesis]` The retail executable also auto-activates a plugin when its `.nam` is present; confirm before relying on it.

### Limits and failures

`[documented]` The top byte of a FormID is the compile index. `00` is the first loaded plugin, `FF` is reserved for dynamically created objects, and the practical ceiling is 255 loaded files, or 254 additional modules after the mandatory first master. See [runtime.md](runtime.md#plugin-initialisation-and-load-order).

`[documented]` A master that appears after its dependent is moved before it. `[hypothesis]` A missing master is reported by name and the engine continues where it can; the exact recovery path, and the path for a file above version 1.34, are not fully public. OpenFNV's first-slice hard error is a deliberate safety choice, not a parity claim.

### Reproducibility

Load order depends on file modification times. A reproducible parity run must either preserve the retail file times or record an explicit order and state that it is equivalent. `Plugins.txt` alone is not enough. This is a test-harness requirement, not a parser rule.

## DLC mounting

A DLC is not a separate mount format. It is an ordinary master plugin plus its archives plus optional `.nam`. Mounting is the interaction of four things:

1. **Activation.** `Plugins.txt`, `sTestFile1..10`, and possibly `.nam` decide whether the plugin is active.
2. **Order.** Master flag and modification time place the plugin in the compiled list; masters are moved before dependents.
3. **Compile index.** The plugin gets an 8-bit slot. Its own records and its references are remapped from file-local master indexes to that slot.
4. **Archives.** The loader associates the plugin's archives by name and inserts them in the archive priority order.

`[documented]` The GECK BSA page says archives are loaded in the configured `SArchiveList` order and then in plugin load order, with alpha-numeric order among multiple archives for one plugin; the first archive to contain a path wins.

`[hypothesis]` The exact association rule is a name prefix: a plugin opens `<stem>.bsa`, `<stem> - Main.bsa`, `<stem> - Sounds.bsa`, and similar names. The shipped names fit that pattern. The precise matching and insertion algorithm is not public and should not be hard-coded from the file list alone.

`[observed]` The retail add-on archives fit the pattern exactly: four story add-ons and Gun Runners' Arsenal have `- Main` and `- Sounds`; the four pre-order packs have only `- Main`. Voice and LIP files for the story add-ons live in `- Main`, not in a separate voice archive.

### FormID and override consequences

`[observed]` The base master's records use top byte `0`. Add-on records use top byte `1` because their only master is `FalloutNV.esm`. The pre-order packs declare their records in top byte `0`, which is the base master's space. That is an injection into another plugin's ID space, not a new master.

`[observed]` Gun Runners' Arsenal has records in `0`, records in `1`, and one record with top byte `2` even though it has one master. The shipped data therefore contains a record whose top byte is not a valid master index. The recovery rule needs confirmation.

`[documented]` When two plugins define the same global FormID, the later plugin wins. When two archives contain the same path, the earlier archive wins. These are opposite rules and both matter.

## Archive precedence

`[documented]` The archive settings are `[Archive] bUseArchives`, `SArchiveList`, `bInvalidateOlderFiles` and `SInvalidationFile`. With archive use on and older-file invalidation on, a loose file under the data directory wins over an archive entry. With invalidation off, the archive is consulted first and a loose file is a fallback.

`[documented]` The GECK page says the configured `SArchiveList` is considered before plugin-associated archives, and the first archive in priority order that contains the path wins. `[observed]` In practice the add-on and update archives override base assets, so the effective priority is not the literal text order alone. `[hypothesis]` The exact insertion point for update, add-on and later mod archives is a loader rule that needs confirmation; the full per-lookup rule is on the [BSA and paths page](../formats/bsa-paths.md).

`[observed]` The shipped `SArchiveList` names six base archives. `Fallout - Invalidation.bsa` is present but not listed; it appears to be an archive-invalidation marker. `Update.bsa` is present and not listed, and it contains overrides of base meshes, textures and sounds. `[hypothesis]` The engine mounts `Update.bsa` by a fixed name or a separate rule; the exact mechanism is not public.

`[observed]` Add-on archives override base assets, and `Update.bsa` overrides some base assets. The effective priority is therefore not the literal order of the `SArchiveList` text alone. Reproduce the result, not a guessed insertion algorithm.

`[documented]` Archive content flags classify files as meshes, textures, menus, sounds, voices, shaders, trees, fonts or misc. `[hypothesis]` The original loader prefers type-matched archives and falls back to any archive with the hash; the fallback is in the BSA page and needs a real-data check.

`[documented]` Audio must not be compressed in a BSA. This is a hard constraint for voice and sound archives, not an optimisation.

## 64-bit-safe parsing

The retail executable is a 32-bit Win32 binary. The on-disk formats are full of 32-bit offsets, sizes and counts, and some fields use the high bit as a flag. A 64-bit reader must widen deliberately and check every conversion.

| Area | On-disk width / trap | Safe contract |
| --- | --- | --- |
| File positions | `u32` in BSA and ESM; a file can approach 4 GiB | Store positions as `u64` or `usize`; convert with checked `try_from`; reject a position past the file |
| ESM group size | `u32`, includes the 24-byte header | Validate against parent and file; require forward progress; bound nesting |
| ESM record size | `u32`, excludes the header | Check `offset + 24 + size` without wrapping |
| Subrecord size | `u16`; `XXXX` carries a `u32` | Read `XXXX` before the target; cap allocation; reject a missing target |
| Compressed record | `u32` uncompressed size plus zlib | Cap the declared size; verify exact output; reject trailing data |
| BSA size word | Low 30 bits size; bit 30 compression toggle; bit 31 a marker | Mask flags before interpreting size; never cast the raw word to a byte count |
| BSA folder offset | `u32` with a public v104 quirk; the value is not a plain absolute block offset | Follow the public v104 rule (subtract the file-name-block length) and validate the result; do not trust it blindly. Reconcile this with the current wording in [BSA and paths](../formats/bsa-paths.md) before code depends on it |
| BSA hash | `u64`; rolling arithmetic modulo 2^32 | Use wrapping 32-bit arithmetic; compare the full 64-bit hash |
| NIF block table | `u32` counts, `u32` block sizes, `u32` references; `0xFFFFFFFF` null | Bound every count against remaining bytes; use `u32` block ids, not pointer-sized ids |
| NIF strings | `u32` indices into a string table | Validate index; missing string is an empty name, not a panic |
| DDS dimensions | `u32`; block count is a product | Compute in `u64`; reject overflow and absurd allocations; clamp partial blocks |
| FormID | `u32`; top byte is an 8-bit compile index | Keep 32-bit on disk and in the model; do not widen to 64-bit; use newtypes |
| LIP frame count | `u32`; body is frames × channels × 4 bytes | Multiply in `u64`; cap encoded and expanded sizes |
| XML/INI text | Windows-1252 bytes, not UTF-8 | Decode explicitly; do not validate as UTF-8; preserve unknown bytes |
| Load-order time | OS file metadata, not a serialized 32-bit time | Read the platform metadata; do not invent a timestamp from the file contents |
| Native layout | No pointers, `long`, or host `repr(C)` structs in file data | Read fields with an explicit little-endian cursor; never cast a file slice to a struct |

Two rules cover most of the risk:

- The format crate owns a checked cursor. Every read consumes a bounded slice, and every size is validated before allocation.
- The engine owns 64-bit indices and handles. File-local IDs, block indices and compile indexes stay at their on-disk width until a typed conversion says otherwise.

## Format facts and implementation boundary

| Question | Home |
| --- | --- |
| What bytes are in an ESM, BSA, NIF, DDS or LAND file? | [docs/formats/](../formats/) |
| Which official plugins, archives and asset families exist? | This page |
| How are plugins activated, ordered and mounted? | This page, with the record rule linked to [ESM container](../formats/esm-container.md) and the lookup rule linked to [BSA paths](../formats/bsa-paths.md) |
| What is the accepted record model, asset source and world model? | [docs/adr/](../adr/) |
| How is parity observed and compared? | [acceptance.md](acceptance.md) |
| What is the runtime frame, timer and script order? | [runtime.md](runtime.md) |
| What are the local retail paths and decompilation line references? | `.scratch/openfnv/`, gitignored |
| What code parses a format? | The formats crate and its tests, not this page |

This page does not prescribe an API, a struct layout, a cache, a task graph or a parser design. Those are implementation decisions. The inventory constrains them only with the safety invariants above and the coverage list below.

## Coverage risks

| Risk | Why it matters | Status |
| --- | --- | --- |
| SPT trees | Ten files, but no public binary specification and a proprietary generation algorithm | `[hypothesis]`; largest visual gap |
| Shader packages | Sixteen D3D9 packages; no official bytecode contract | `[hypothesis]`; render parity risk |
| Bink video | One intro; proprietary codec and licensing | `[documented]` identity; decoder open |
| FNT/TEX fonts | Nine fonts; undocumented atlas layout; affects every menu | `[hypothesis]` |
| LIP lip sync | 60,700 files; undocumented layout and channel semantics | `[hypothesis]` |
| UI XML | 120 files; lenient parser and expression language, not strict XML | `[hypothesis]` parser details |
| FaceGen | Official SDK layouts, but runtime assembly and morph application need oracle checks | `[documented]` files; `[hypothesis]` behaviour |
| Distant LOD | `.dlodsettings`, `.dat` and generated LOD meshes are a separate streaming system | `[hypothesis]` layout |
| Localized builds | String tables, `_lang` plugins and font overrides are a separate content axis | open |

## Open decisions

1. **Canonical retail set.** Which build, locale and DLC set is the oracle? The inventory uses a PC 1.4.0.525 install; a localized build can add `_lang` plugins, string tables and fonts.
2. **Archive list authority.** Is the shipped `Fallout_default.ini` list, the GECK default list, or the files actually present the source of truth? How is `Update.bsa` mounted, and should OpenFNV reproduce that or require an explicit list?
3. **`.nam` activation.** Is `.nam` auto-activation a retail runtime rule or a GECK convenience? If it is runtime, does OpenFNV reproduce it?
4. **Load-order input.** Does parity require timestamp ordering, or is an explicit order with recorded equivalence enough? The current record model takes an explicit order; the retail engine uses dates.
5. **Missing-master policy.** Reproduce the engine's report-and-continue path, or keep the current hard error and record it as a known difference?
6. **Out-of-range FormID index.** Confirm the GRA `0x02` record's recovery rule. Do not generalise from one file.
7. **SPT strategy.** Implement SpeedTree-compatible generation, use a licensed runtime, or replace trees and record a known difference? This decides whether the vegetation claim is parity.
8. **Shader strategy.** Consume D3D9 bytecode, reimplement the shading model, or define a known difference? The 16 packages are the only shipped source of the original shader behaviour.
9. **Bink strategy.** Implement a Bink decoder, license a player, or skip the intro as a known difference? Licensing is a separate constraint from GPLv3.
10. **Undocumented formats.** Which of FNT/TEX, LIP, XML and SPT get an oracle-backed reader first, and which are allowed to remain known differences at the first full-parity checkpoint?
11. **Localized content.** Are official localized plugins, string tables and font overrides in scope, or is the canonical set English-only?
12. **Record-schema source.** fopdoc and xEdit definitions are public but not identical to the engine's internal schema. Which disagreements are known differences, and which are parser bugs?
13. **BSA folder offset.** Public v104 notes and the current [BSA page](../formats/bsa-paths.md) disagree on whether the folder-record offset is absolute. Reconcile before implementing archive traversal.

## Sources

### Public documentation

- GECK Wiki, *Category:Data Files* — master/plugin distinction, dependencies, load order and `.nam` files. <https://geckwiki.com/index.php/Category:Data_Files>
- GECK Wiki, *BSA Files* — archive contents, load order, archive flags, file flags and archive invalidation. <https://geckwiki.com/index.php/BSA_Files>
- GECK Wiki, *INI Settings* — `[Archive]` defaults, `[Fonts]` slots and the shipped archive list. <https://geckwiki.com/index.php?title=INI_Settings>
- GECK Wiki, *Facial Animation* — voice directory shape, OGG format and LIP generation. <https://geckwiki.com/index.php/Facial_Animation>
- GECK Wiki, *Sound* — WAV/OGG/MP3 use and streaming constraints. <https://geckwiki.com/index.php/Sound>
- GECK Wiki, *Tutorial: Understanding XML* — menu XML, text elements and font slots. <https://geckwiki.com/index.php?title=Tutorial%3A_Understanding_XML>
- GECK Wiki, *Form Type IDs* — Fallout: New Vegas form-type table. <https://geckwiki.com/index.php/Form_Type_IDs>
- GECK Wiki, *Animation Tab* — KF role, `NiControllerSequence`, start/stop times, text keys and interpolators. <https://geckwiki.com/index.php/Animation_Tab>
- GECK Wiki, *TRI Files* — FaceGen `TRI` role and morph names. <https://geckwiki.com/index.php?title=TRI_Files>
- GECK Wiki, *NIF Shader Properties* — shader properties and flags. <https://geckwiki.com/index.php?title=NIF_Shader_Properties>
- Fallout Wiki, *BSA file* — official archive lists for the base game and each add-on. <https://fallout.wiki/wiki/BSA_file>
- Fallout Wiki, *Fallout: New Vegas add-ons* — story add-ons, Courier's Stash and Gun Runners' Arsenal. <https://fallout.fandom.com/wiki/Fallout:_New_Vegas_add-ons>
- Bethesda Support, *How do I access each DLC in Fallout: New Vegas?* — add-on roles and level-cap effect. <https://help.bethesda.net/app/answers/detail/a_id/66253>
- Fallout Wiki, *SpeedTree* — SpeedTree use in Fallout 3 and New Vegas. <https://fallout.wiki/wiki/SpeedTree>
- Fallout Wiki, *Resource:Bink Video* — Bink `.bik`/`.bk2` identity. <https://fallout.wiki/wiki/Resource:Bink_Video>
- Fallout Wiki, *Fallout.ini* — `[Archive]` and `[Fonts]` sections and file locations. <https://fallout.wiki/wiki/Fallout.ini>
- LOOT, *Introduction to Load Orders* — Fallout 3/New Vegas timestamp ordering and `plugins.txt` location. <https://loot.github.io/docs/help/Introduction-To-Load-Orders.html>
- UESP, *Skyrim Mod:Archive File Format* — BSA v104 header, folder/file records, name blocks, compression and the folder-offset quirk. <https://en.uesp.net/wiki/Skyrim_Mod:Archive_File_Format>
- UESP, *Oblivion Mod:BSA File Format* — BSA v103/v104 field definitions. <https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format>
- fopdoc, *Fallout: New Vegas records* — record and subrecord schema. <https://tes5edit.github.io/fopdoc/FalloutNV/Records.html>
- fopdoc, *Fallout: New Vegas `TES4`* — plugin header. <https://tes5edit.github.io/fopdoc/FalloutNV/Records/TES4.html>
- fopdoc, *Fallout: New Vegas `TREE`* — seeds, tree data and billboard dimensions. <https://tes5edit.github.io/fopdoc/FalloutNV/Records/TREE.html>
- NIF File Format Library, *nif.xml* — NIF/KF header, blocks, controllers and interpolators. <https://www.niftools.org/nifxml/>
- Microsoft, *DDS programming guide* — header, pixel format and block compression. <https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header>
- FaceGen SDK, *File Formats* — CTL, EGM, EGT and TRI layouts. <https://facegen.com/dl/sdk/doc/manual/fileformats.html>

### Retail observation

The official plugin list, master lists, archive list, archive flags, asset counts, record signature count and FormID top-byte patterns were read from one retail PC installation with independent file walks. No retail data, decoded asset or absolute path is recorded in this repository. Counts are descriptive, not an acceptance oracle.

### Secondary leads

These are suggestions for where to look, not authority for an expected value. They support the `[hypothesis]` tags on the undocumented formats.

- FNVLODGen documentation for `.dlodsettings` and generated distant LOD. <https://www.nexusmods.com/newvegas/mods/58562>
- NewVegasHDR design notes for the `.sdp` package shape and D3D9 shader bytecode. <https://github.com/masonpetrosky/NewVegasHDR/blob/main/docs/plan.md>

### Not used as authority

No local decompilation claim is used as an expected value in this page. The decompilation is useful for finding a behaviour to probe; every such probe must be confirmed against the retail runtime or public documentation before it becomes a parity fact.
