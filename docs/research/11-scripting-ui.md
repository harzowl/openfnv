# Research 11: Scripting, UI and localization parity

Status: research note, not a design or an implementation plan. The retail game is the oracle; a reading from the decompilation reference is a hypothesis until the oracle or public documentation confirms it [S31]. Evidence used here is public documentation, the reference checkout, and a read-only inspection of a legal 1.4.0.525 install; the inspection read archive file names and `TES4` header flags, and no game files or decompiled output are committed [S59].

## Question

What are the scope and replacement options for scripting, the UI and localization in Fallout: New Vegas 1.4.0.525? The ticket names Papyrus and Scaleform. Both names belong to later Bethesda technology, not to this game [S1][S2][S22].

## Finding in one paragraph

FNV does not run Papyrus. It runs the TES4-era script system that the community calls ObScript, TESScript or GECK script: source text and compiled bytecode in `SCPT` records, a bytecode VM, a fixed opcode table, and `Begin`/`End` event blocks [S4][S16][S29]. FNV does not use Scaleform GFx either. Its menus and HUD are a Gamebryo XML tile system: XML documents under `Data\Menus`, a typed tile/trait model, DDS textures and bitmap FNT/TEX fonts [S17][S22][S23][S29]. The retail menu archive contains 117 distinct XML entries and no SWF/GFX entries [S59]. Localization is split across plugin strings, GameSettings and language-specific asset paths, with single-byte text and optional external string tables [S18][S25][S27][S29]. The replaceable parts are the renderer, the XML parser, the text rasterizer and the string store. The parts that must keep their observable behaviour are the VM, the opcode semantics, the event/quest order, the tile trait semantics, the font metrics and the string resolution order [S29][S31].

## Decision this unblocks

The map can settle these four points.

1. **Scripting is a first-party game subsystem, not middleware.** Build a Rust bytecode VM for the vanilla `SCDA` stream and a command host that implements the game's opcodes. Do not build a Papyrus runtime, and do not make NVSE binary compatibility the parity baseline. Treat NVSE as a third-party extension layer with its own command/event surface [S13][S14][S16][S29].
2. **The UI is a data-driven tile system, not Scaleform.** Parse the menu XML into a typed tile/trait graph, evaluate the trait operators, and render through a host interface. Keep the menu classes, tile traits, fade/stacking rules and input model as the contract [S17][S22][S29].
3. **Localization is a string-resolution layer plus a locale catalogue.** Resolve inline plugin strings or the `.STRINGS`/`.DLSTRINGS`/`.ILSTRINGS` tables, then apply the UI's GameSetting and `:LANGUAGE` fallback, then the language-specific asset paths. Use UTF-8 internally but preserve the original bytes at the boundary [S18][S25][S27][S29].
4. **Parity is proved by traces, not screenshots alone.** Capture opcode execution, quest stage/result order, event order, tile state, resolved strings and font metrics. Raw captures stay outside the repository [S31][S32].

This unblocks design work for a `script` core crate, a `ui` host layer and a `text`/localization layer. It does not decide NVSE plugin ABI compatibility, a source-to-bytecode compiler, full Unicode text, or accessibility support; those remain separate questions.

## Scripting surface inventory

### Language, records and types

The vanilla language is the one documented by the GECK: case-insensitive, `ScriptName`/`scn`, `Begin`/`End` blocks, typed local variables, `set ... to ...`, `if`/`elseif`/`else`/`endif`, `while`/`endwhile`, and a fixed command set [S4][S5][S16]. Papyrus is a different, object-oriented language with `.psc` sources and `.pex` bytecode; it was created for the Creation Kit and first appeared in Skyrim, as an evolution of the ObScript used by Fallout 3 and New Vegas [S1][S2][S3].

FNV stores scripts as `SCPT` records. The TES4 `SCPT` shape is a header, compiled bytecode, source text, local-variable records and reference records [S16]. The reference's `Script` record carries the same pieces: a header with variable count, reference ID, compiled size, data offset and quest/effect/compiled flags; source text; compiled data; a referenced-object list; and a variable list [S29]. Script types are object, quest and effect [S4][S29].

### Bytecode and VM

The compiled stream is a sequence of 2-byte opcodes. The TES4 format documents a 2-byte opcode, a 2-byte argument length, an optional 2-byte argument count, then the arguments; strings are length-prefixed, integers use a tagged 4-byte form, floats a tagged 8-byte form, and expressions are postfix [S16]. The FNV reference's line reader reads a 2-byte opcode at the data offset, optionally reads a 2-byte reference index for the reference-function pseudo-opcode, then reads the next 2-byte opcode and the line size [S29]. The shared format documentation is for Oblivion; the FNV-specific wire deltas are not fully established here and are listed as an open question [S16][S29].

The reference exposes the opcode sections directly [S29]:

| Section | Range | Count | Role |
| --- | ---: | ---: | --- |
| Flow | 16-31 | 16 | begin/end, short/long/float, set, if/else/elseif/endif, while/endwhile, reference function, script name, return, ref |
| Console | 256-461 | 206 | debug and console commands such as toggles, save/load, memory and render diagnostics |
| Script functions | 4096-4730 | 635 | gameplay commands: actor values, inventory, quests, combat, AI, UI, imagespace, math |
| Done | 65535 | 1 | end of script |

The function section covers the whole gameplay surface, not a small helper library. Examples include `GetDistance`, `AddItem`, `SetPos`, `GetActorValue`, `SetStage`, `GetStage`, `StartQuest`, `StopQuest`, `SetObjectiveDisplayed`, `AddPerk`, `Cast`, `PlayGroup`, the menu-opening functions such as `ShowBarterMenu`, and the math functions `Sin`, `Cos`, `Tan`, `Sqrt`, `Log`, `Abs` [S29]. The exact argument encoding of each command is not in the enum; it is part of the opcode's implementation and must be captured per command [S16][S29].

The VM is a line interpreter. The reference's `ScriptRunner` keeps the current container, object, locals, topic info, global, running script, error state, `if` and `while` stack depths, and block offsets; it reads a line, evaluates it, and can stop execution on an error [S29]. `ScriptRunManager` pools the reusable runner and runs a script with owner, locals, container and effect flags [S29]. Local variables are stored as a double plus an `isString` flag, with reference values kept separately [S29]. The save format preserves locals by index, which is why renaming or reordering variables can break saves [S16].

The compiler is in the game. The reference's `ScriptCompiler` has entry points for a partial script, a line, expression parsing and block verification [S29]. Source text is stored in the record, so a recompiler can be built, but the compiler's exact grammar, error codes and variable-index allocation are observable behaviour [S16][S29].

### Events and quest flow

`Begin` blocks are the event surface. Each run evaluates every block's condition in order; a matching block executes. Parameterized blocks can repeat for different subjects, and the unparameterized block also runs [S5]. The block types are [S5]:

| Group | Block types |
| --- | --- |
| Frame | `GameMode`, `MenuMode` (optional menu type) |
| Reference | `OnActivate`, `OnAdd`, `OnEquip`, `OnUnequip`, `OnDrop`, `OnHit`, `OnHitWith`, `OnDeath`, `OnMurder`, `OnCombatEnd`, `OnLoad`, `OnMagicEffectHit`, `OnSell`, `OnTrigger`, `OnStartCombat`, `OnTriggerEnter`, `OnTriggerLeave`, `OnActorEquip`, `OnActorUnequip`, `OnReset`, `OnOpen`, `OnClose`, `OnGrab`, `OnRelease`, `OnDestructionStageChange`, `OnFire`, `OnNPCActivate` |
| Package / dialogue | `OnPackageStart`, `OnPackageDone`, `OnPackageChange`, `SayToDone` |
| Effect | `ScriptEffectStart`, `ScriptEffectFinish`, `ScriptEffectUpdate` |
| Extender | `Function` (NVSE user-defined functions) |

`GameMode` runs every frame outside menus for object and effect scripts; a quest script runs on its processing delay, default five seconds, configurable in Quest Data or with `SetQuestDelay` [S6][S10]. `MenuMode` is the menu counterpart [S6][S5].

Quest flow is a small state machine with observable ordering:

1. `SetStage` sets a stage. If the quest is not running, it starts the quest [S8].
2. Each stage item whose conditions pass runs its result script, records its log entry (documentation only in FNV), may complete or fail the quest, and may select the next quest [S9].
3. The stage result script runs immediately; the caller is halted until it finishes. Recursive `SetStage` calls are allowed, and the new result script runs in place of the call before the old result script continues [S8].
4. A quest can be completed while still running. `StopQuest` stops script processing but keeps the quest and its variables [S7].
5. `Allow Repeated Stages` decides whether a stage can fire more than once; a completed quest without that flag refuses to re-run a stage [S9][S29].
6. Objectives have four states: dormant, displayed, completed, and completed-and-displayed. Displaying an objective starts the quest [S7][S29].
7. Quest stage scripts are save-baked [S9].

Dialogue result scripts are the other major result-script site; a topic info carries result scripts and runs them on the speaker or end [S29]. Magic-effect scripts use the `ScriptEffect*` blocks and receive elapsed seconds [S5][S29]. The console has its own opcode section and shares the same command machinery [S29].

### Extender assumptions

NVSE is a 32-bit Windows DLL plus loader that hooks the retail executable; it does not modify the executable on disk [S15][S23]. It is version-specific: xNVSE supports the Steam and GOG releases, and explicitly not every store variant [S15]. That is an important boundary: an OpenFNV binary is not the retail executable, so an NVSE DLL cannot be dropped into it and expected to work.

The opcode contract explains why extenders are invasive. The base game owns `0x0000-0x13FF`; NVSE owns `0x1400-0x1FFF`; plugins claim disjoint ranges, for example JIP LN `0x2200-0x2FFF` and JohnnyGuitar `0x3100-0x35FF` [S13]. Compiled scripts contain the numeric opcode, so moving a command to another opcode invalidates already compiled scripts [S14]. A command's opcode is therefore part of the saved/modded artifact, not an internal detail [S14].

NVSE adds capabilities that vanilla does not have: user-defined functions, lambdas, arrays and strings, and event handlers that can run before or after an object's block and can pass event arguments [S11][S12][S14]. User-defined functions require NVSE v4 and have a recursion limit of 30 nested calls [S11]. Event handlers can run before the corresponding block and can observe events that would otherwise be prevented, such as `OnActivate`; `OnHit` handlers run before damage is dealt [S12]. NVSE also exposes UI tile access (`GetUIFloat`, `SetUIFloat`, `GetUIString`, `SetUIString`) and XML injection through plugins [S17][S22][S29].

The practical extender assumptions are:

| Assumption | Consequence for OpenFNV |
| --- | --- |
| A specific retail executable version and address layout | NVSE DLLs and address-based plugins are not portable to a different binary [S15] |
| Opcodes are persistent identifiers in compiled scripts | A replacement must either keep the exact opcode map or recompile/translate scripts [S14] |
| Vanilla has no UDFs, lambdas, arrays or string type | Those are extension semantics, not baseline parity [S11] |
| Many mods require NVSE and one or more plugins | Supporting the ecosystem is a separate ABI/command compatibility decision [S13][S15] |
| UI mods manipulate XML tile paths and GameSettings | The tile trait model and string resolution are part of the modding contract [S17][S22] |

## UI and localization inventory

### No Scaleform in FNV

FNV's interface is not Scaleform GFx. The independent FalloutNV Access port describes the gap directly: Fallout 4 uses Scaleform GFx (Flash/SWF, ActionScript 3), while New Vegas uses a proprietary XML tile system inherited from Gamebryo [S22][S23]. The GECK's XML guide describes the same system: menus and HUD components are XML object elements, property elements (traits) and operator elements, translated by the game's own parser [S17]. Scaleform's own documentation describes a different architecture: SWF movies, an ActionScript runtime, a GFx loader and a C++ UI manager [S28]. None of those are in the FNV menu path [S17][S29]. The retail archive confirms the negative: the menu archive contains 117 distinct XML entries and no `.swf` or `.gfx` entries [S59].

The reference reinforces this. `Menu` is an XML-backed tile container with menu class, modal state, fade state and input handlers; `Tile` is a scene-graph-backed UI node with typed subclasses for rectangles, images, text, 3D, menus, hot rectangles, windows and radial menus; text is drawn from a bitmap font atlas [S29]. There is no GFx/Flash runtime in the reference's menu units [S29].

### Menu classes

The reference declares 38 `Menu` subclasses [S29]. They group into:

| Group | Menus |
| --- | --- |
| HUD and overlays | `HUDMainMenu`, `MessageMenu`, `QuantityMenu`, `TutorialMenu`, `CompanionWheelMenu`, `VATSMenu` |
| Pip-Boy pages | `InventoryMenu`, `StatsMenu`, `MapMenu`, `RepairMenu`, `ItemModMenu`, `SPECIALBookMenu` |
| World interaction | `ContainerMenu`, `BarterMenu`, `DialogMenu`, `RepairServicesMenu`, `ComputersMenu`, `HackingMenu`, `LockPickMenu` |
| Character and progression | `CharGenMenu`, `LevelUpMenu`, `RaceSexMenu`, `TraitMenu`, `TraitSelectMenu`, `SurgeryMenu`, `PlayerNameEntryMenu`, `TextEditMenu` |
| Casino and mini-games | `CaravanMenu`, `BlackJackMenu`, `RouletteMenu`, `SlotMachineMenu`, `LoveTesterMenu` |
| System and content | `StartMenu`, `LoadingMenu`, `CreditsMenu`, `SleepWaitMenu`, `BookMenu`, `RecipeMenu` |

The reference names at least 28 distinct menu XML paths under `Data\Menus`, including `Main\hud_main_menu.xml`, `Main\inventory_menu.xml`, `Main\stats_menu.xml`, `Main\map_menu.xml`, `Dialog\dialog_menu.xml`, `Options\start_menu.xml`, `container_menu.xml`, `barter_menu.xml`-family paths, `VATS_menu.xml`, `CharGen\SPECIALBookMenu.xml`, `CharGen\love_tester_menu.xml` and `Options\credits_menu.xml` [S29]. The retail `Fallout - Misc.bsa` contains 117 distinct XML entries, including prefabs and fragments, so the reference's 28 named menu documents are a subset of the XML surface [S59]. The list is not exhaustive because many menus are loaded through table-driven paths rather than a literal string [S29].

Only one menu is visible at a time in the normal flow; opening a menu hides the HUD, and closing it restores the HUD [S24]. The reference's interface manager keeps a ten-entry menu stack, an active menu, a modal menu ID, fade state and the input focus tile [S29]. Menus can be modal or non-modal, can pause the game, and have fade-in/fade-out states [S17][S29].

### Tile model and traits

The XML object elements are the UI's widget types [S17][S29]:

| Element | Meaning |
| --- | --- |
| `menu` | Root of a menu document; carries class, stacking type and visibility |
| `rect` | Invisible rectangle that positions and clips children |
| `image` | Textured quad; filename relative to `Data\Textures` |
| `text` | Text tile; string, font, justify, wrap width, max lines, colour |
| `nif` | 3D model tile used by rendered menus and HUD elements |
| `hotrect` | Clickable/hoverable region |
| `window` | Window/container element |
| `radial` | Radial menu container |
| `template` | Reusable tile definition |

Traits are the properties of those elements. The original supports numeric and string traits, copy/add/subtract/multiply/divide/min/max/modulo/floor/ceil/abs/round, comparisons, boolean `and`/`or`/`not`, `onlyif`/`onlyifnot`, `ref`, and parentheses [S17][S29]. The reference's `Tile::VALUE_ACTION` enum confirms the operator set and its numeric IDs [S29]. Traits can reference `me()`, `parent()`, `sibling(name)`, `child(name)` and `screen()`, and can read/write `io()` values that scripts set with `SetUIFloat`/`SetUIString` [S17]. XML `include` pulls in shared fragments; templates instantiate repeated rows [S17].

This is a live dataflow system, not a static layout. When a script changes a trait, dependent traits re-evaluate immediately [S17]. That is the core semantic that a replacement UI must preserve.

### HUD and Pip-Boy

`HUDMainMenu` is a large, code-driven menu: 87 tile pointers, a message list, a subtitle array, quest-objective updates, XP updates, radiation updates, a compass, a target display and a HUD-mode enum covering normal play, Pip-Boy, start/load, dialogue, VATS, container, sit/sleep, chargen, hacking, terminal, message, SPECIAL book, love tester, vanity, iron sights, sniper, movie and casino [S29]. The HUD is therefore only partly XML-driven; the menu class fills many tiles and timers from code [S29].

The Pip-Boy is a rendered menu, not a flat XML page. `FOPipboyManager` extends `FORenderedMenu`, owns a 3D Pip-Boy root, a third-person root, screen geometry, knobs, button glow, gauge objects, scanline and light settings, and a screen texture [S29]. The Pip-Boy tabs still use XML menu pages for the screen content, but the device, knobs, light and screen are scene-graph objects [S29]. The same pattern applies to race/sex and terminal rendered menus [S29].

### Fonts and text

FNV uses eight bitmap font slots, loaded from the INI settings `SFontFile_1` through `SFontFile_8` [S18]. The reference's `FontManager` holds exactly eight `Font` pointers [S29]. The original limit is structural: JIP LN's extra-font feature adds 22 slots to the existing 8 rather than replacing them [S19]. The retail texture archive contains 18 `.fnt` font files, covering the eight slots and their variant faces [S59]. Each font is a `.fnt` metrics file plus one or more `.tex` texture pages under `Textures\Fonts`; the reference's `FontData` holds a baseline, up to eight texture file names, and 256 `FontLetter` records, each with UVs and width/height/leading/spacing/top-edge metrics [S29]. The font loader reads the `.fnt` file and each `.tex` page directly [S29].

The text pipeline is more than glyph blitting [S29]:

- `&name;` entities are replaced from the interface's text-replacement table, then from GameSettings and INI settings; a `:LANGUAGE` suffix is tried as a fallback [S29].
- Named globals, `PCName`, `PCRace`, `PCSex`, `PCSexPronoun` and `PCSexPossessive` are substituted [S29].
- A replacement that ends in a backslash is treated as an inline icon path; the icon is added to the font's icon list and drawn in the text run [S29].
- Text is wrapped by width and max lines, with soft-hyphen and word-break handling; it measures per-glyph widths and line heights [S29].
- Smart quotes are normalized [S29].
- `Font::PrepText` handles the layout and line breaking; `FontManager::CollectTo` expands `&...;` settings while scanning [S29].

The original is a single-byte text path: `char*`, `BSStringT<char>`, `SStr`, a 256-entry glyph table and a `TileText` multibyte flag [S29]. There is no general Unicode shaping path in the vanilla UI [S29]. The tNVSE mod adds FreeType SDF rendering and multibyte encodings as an extension, which is evidence that the vanilla path is bitmap and single-byte [S21].

Text strings come from several places, not one translation table:

1. GameSettings and INI settings, especially `s*` strings, with a `:LANGUAGE` fallback [S29].
2. Hardcoded strings in menu code, some applied only when the language is English [S29].
3. XML text traits and included fragments [S17].
4. Plugin records (names, descriptions, dialogue, quest log text) [S25][S27].
5. Inline icons and game-setting entities embedded in any of the above [S29].

### Strings, encoding and localization

The reference's game-language enum has five values: English, German, French, Spanish and Italian [S29]. The engine also has a generic 17-language system utility, but the game's own `LANGUAGE` enum is the five-value one [S29]. The retail release-language set is outside this note. Language affects more than text: `ConvertLocalizedString` swaps platform and language path segments in asset paths, so voices, textures and other localized assets can live in language-specific directories [S29].

Plugin strings have two possible storage modes in the shared TES4 format:

| Mode | Storage | Encoding |
| --- | --- | --- |
| Inline | Text bytes directly in the subrecord, null-terminated | Windows-1252 is the default code page for FNV/Oblivion-era string data [S27] |
| External | A 32-bit string ID in the subrecord; text in `Data\Strings\{Plugin}_{Language}.STRINGS`, `.DLSTRINGS`, `.ILSTRINGS` | No marker; language suffix selects the code page, with fallback [S25] |

The external tables have an 8-byte header (count, data size), a directory of string ID and offset pairs, and a data area. `.STRINGS` entries are null-terminated; `.DLSTRINGS` and `.ILSTRINGS` entries are length-prefixed [S25][S26]. xEdit routes `DESC` (except in `LSCR`), quest `CNAM` and book `CNAM` to `.DLSTRINGS`; `INFO` subrecords other than `RNAM` to `.ILSTRINGS`; everything else to `.STRINGS` [S25]. That routing is xEdit's rule and is marked unverified for each game's engine, so it is a capture point rather than a settled fact [S25].

The reference's full-name and description components read a string directly from the record chunk [S29]. The ten official plugin headers inspected for this note have the localized flag clear, so their strings are inline; the retail `Data` directory has no `Strings` folder [S59]. That does not prove every official language or every plugin uses inline strings. The external-table path is part of the format and must be supported for localized releases and mods [S25][S26]. Which mode a non-English retail release uses is an open question.

Encoding is the fragile part. FNV-era string data is treated as Windows-1252 by the toolchain, and the string tables carry no encoding marker; the language suffix and a `.cpoverride` file are the only signals [S25][S27]. Windows-1252 has undefined bytes, so a decoder needs an explicit fallback policy [S25]. The UI's 256-glyph font table also means that any character outside a font's glyph set has no glyph in that font [S29].

## Game-owned versus middleware

| Area | Owner | Evidence | Replacement boundary |
| --- | --- | --- | --- |
| Script record, compiler, bytecode VM, opcodes, condition functions | Bethesda game code | `SCPT`/`SCDA` format and the reference's script units [S16][S29] | Replace the VM implementation behind a `ScriptVm`/`CommandHost`; keep opcode semantics and trace |
| Quest, stage, objective and result-script flow | Bethesda game code | Reference's quest/stage/objective units; GECK stage docs [S8][S9][S29] | Replace the director behind a `QuestDirector`; keep order, recursion and save-baked state |
| Event blocks and event ordering | Bethesda game code | GECK `Begin` and `GameMode` [S5][S6] | Replace the dispatcher behind an `EventBus`; keep subject/target and before/after-default ordering |
| Script locals and save state | Bethesda game code | Reference's local/save units; UESP variable indexing [S16][S29] | Replace storage behind a `ScriptStore`; keep index identity and value types |
| Menu XML parser, tile/trait model, menu classes, HUD, Pip-Boy | Bethesda game code | GECK XML guide and reference menu/tile/font units [S17][S29] | Replace parser/renderer behind `TileDocument` and `UiHost`; keep trait semantics, menu classes and input model |
| FNT/TEX font loading and line layout | Bethesda game code | Reference font units; INI font slots [S18][S29] | Replace the rasterizer behind `TextEngine`; keep metrics, glyph order, wrapping and icon substitution |
| GameSettings, INI settings and `:LANGUAGE` fallback | Bethesda game code | Reference interface text replacement; INI settings [S18][S29] | Replace the catalogue behind `LocaleCatalog`; keep lookup order and value formatting |
| Plugin strings and external string tables | Shared TES4 format, game code | UESP/RE.wiki string format [S25][S26] | Replace the table loader behind `StringResolver`; keep ids, routing and byte semantics |
| Gamebryo scene graph, NiNode/NiTriShape/NiScreenElements, textures, streams | Middleware | Reference's Gamebryo units [S29] | Replace with Bevy/wgpu scene and renderer |
| zlib-compressed records and menu XML | Middleware | Reference vendors zlib [S29] | Replace with a Rust zlib implementation |
| Scaleform GFx / Flash | Not present in FNV | FNV UI is XML tiles; Scaleform is the Creation Engine path [S22][S23][S28] | No replacement needed; do not build a GFx host for parity |
| Windows codepages | Platform | FNV-era string data uses Windows-1252 [S27] | Replace with `encoding_rs` at the boundary |
| NVSE and its plugins | Third-party, not shipped middleware | NVSE is a separate loader/DLL [S15] | Out of vanilla parity; optional compatibility layer later |

The key boundary is that middleware replacement is allowed only when the observable effect matches. The project's parity rule already says this for Havok, Gamebryo, SpeedTree and zlib [S31]. The same rule applies to the UI renderer and the text rasterizer: replacing Gamebryo's drawing does not give permission to change the tile trait results, the glyph metrics or the menu timing [S31][S29].

## Candidate Rust options

Versions and licences were read from crates.io on 2026-12-13 unless another source is named. All listed licences are compatible with this GPLv3 project; the project's dependency rules require that check [S30].

### Scripting VM

The general-purpose runtimes reviewed here do not implement the FNV `SCDA` VM [S43][S44][S45][S57]. The VM is the build item, not a dependency. The format and opcode table are public enough to implement a decoder and interpreter [S16][S29].

| Option | Version / licence | Fit | Verdict |
| --- | --- | --- | --- |
| Custom decoder + interpreter | Rust standard library, `zerocopy` 0.8 / `bytemuck` 1.25 for safe reads [S52][S53] | Exact opcode semantics, deterministic ordering, trace hooks | Recommended first implementation |
| `rhai` | 1.27.0, MIT OR Apache-2.0 [S43] | Embeddable dynamic language, easy Rust host functions | Optional for new mod scripting only; cannot run vanilla bytecode |
| `mlua` | 0.12.3, MIT [S44] | Mature Lua runtime, good C interop | Optional new-language layer; not a parity path |
| `wasmtime` | 51.0.1, Apache-2.0 WITH LLVM-exception [S45] | Sandboxed, portable, fast | Overkill for vanilla; possible future mod sandbox |
| `rune` | 0.14.2, MIT OR Apache-2.0 [S57] | Small embeddable language | Optional new-language layer; not a parity path |

A custom VM should decode to an instruction IR first, verify block structure and operand bounds, then execute through a command table keyed by the 16-bit opcode. The command host owns the game semantics; the VM owns control flow, stack, locals, reference resolution and error reporting. That separation is what lets the VM be swapped for a faster one later without changing the trace.

### UI and rendering

The host is Bevy, with a Bevy-free game core [S30]. Bevy's `bevy_ui` is an ECS-driven UI crate that depends on taffy for layout; `bevy_text` uses parley and swash for shaping and rasterization [S33][S34][S35]. That stack is a good host for input, assets and drawing, but its layout model is flexbox/grid, not the FNV absolute tile/trait model [S17][S33][S35]. The FNV layout must stay in the core; Bevy UI can be the renderer and input surface, not the semantic layout engine.

| Option | Version / licence | Fit | Verdict |
| --- | --- | --- | --- |
| `bevy_ui` + `bevy_text` | 0.20.1, MIT OR Apache-2.0 [S33][S34] | Host integration, input, assets, text, accessibility hooks | Recommended host; override layout/text semantics |
| `egui` | 0.38.0, MIT OR Apache-2.0 [S36] | Immediate-mode debug UI, inspectors, tools | Debug/tools only; not a parity renderer |
| `wgpu` | 31.0.1, MIT OR Apache-2.0 [S37] | Custom quad/text renderer if Bevy UI is too opinionated | Fallback renderer |
| `taffy` | 0.16.1, MIT [S35] | Flexbox/grid layout | Only if a tile maps cleanly to flexbox; do not force it |
| `vello` | 0.12.1, Apache-2.0 OR MIT [S58] | Vector path rendering | Not needed: FNV UI is textured quads and bitmap glyphs |
| `lyon` | 1.0.19, MIT OR Apache-2.0 [S56] | Path tessellation | Not needed for the vanilla UI |
| `ruffle` | MIT OR Apache-2.0 [S38] | Rust Flash/SWF emulator | Not applicable: FNV has no SWF path; only relevant to later games' UI mods |

### Text

The vanilla text path is a bitmap font atlas with per-glyph metrics, not a TrueType shaper [S29]. A generic shaping stack is still useful for new content and for non-Latin languages, but it must not change the vanilla metrics or wrapping.

| Option | Version / licence | Fit | Verdict |
| --- | --- | --- | --- |
| Custom FNT/TEX loader + glyph atlas | Rust standard library | Exact 256-glyph order, UVs and metrics | Recommended for vanilla parity |
| `cosmic-text` | 0.19.0, MIT OR Apache-2.0 [S39] | Shaping, bidi, fallback, layout; HarfRust + swash | Good for optional Unicode text, not a drop-in vanilla replacement |
| `parley` | 0.14.0, Apache-2.0 OR MIT [S40] | Text layout and styling; used by Bevy text | Optional new-text backend; same caveat |
| `fontdb` + `ttf-parser` | 0.24.0 (MIT), 0.25.1 (MIT OR Apache-2.0) [S41][S42] | Font discovery and parsing for TTF/OTF | Needed only for new fonts, not FNT/TEX |
| `swash` | 0.2.10, Apache-2.0 OR MIT [S34] | Glyph rasterization | Transitive in Bevy/cosmic-text; not the FNT path |

A practical split is: vanilla fonts use a hand-written FNT/TEX loader and the FNV line breaker; new Unicode content uses `cosmic-text` or `parley` behind the same `TextEngine` interface. The trace must record which engine produced a line so a mismatch is attributable.

### Localization

| Option | Version / licence | Fit | Verdict |
| --- | --- | --- | --- |
| `encoding_rs` | 0.8.44, (Apache-2.0 OR MIT) AND BSD-3-Clause [S46] | Windows-1252 decode/encode, explicit fallback | Recommended for the boundary |
| `fluent` | 0.17.0, Apache-2.0 OR MIT [S47] | Message catalogues for new translations | Optional for new content; not the vanilla format |
| `icu` | 2.4.0, Unicode-3.0 [S48] | Plural, gender, segmentation, locale data | Optional for new languages; not needed for vanilla |
| `unic-langid` / `sys-locale` | 0.9.6 / 0.3.2, MIT OR Apache-2.0 [S49] | Locale identifiers and system locale detection | Optional host integration |

The vanilla string resolver should stay small and explicit: load the plugin's inline string or the external table entry, decode with the language's code page, then apply the UI replacement chain. Fluent/ICU are for new localized content or a future translation workflow, not for reproducing FNV's byte-level behaviour [S25][S29].

### Parsing and support

| Option | Version / licence | Fit |
| --- | --- | --- |
| `quick-xml` | 0.42.0, MIT [S50] | Streaming XML parser for menu documents |
| `roxmltree` | 0.21.3, MIT OR Apache-2.0 [S51] | Read-only DOM for small menu XML files |
| `zerocopy` / `bytemuck` | 0.8.66 / 1.25.2, BSD-2-Clause OR Apache-2.0 OR MIT [S52][S53] | Safe byte decoding for records and bytecode |
| `flate2` / `miniz_oxide` | 1.1.11 / 0.9.1, MIT OR Apache-2.0 [S54] | zlib for compressed records and menu XML |
| `accesskit` | 0.25.2, MIT OR Apache-2.0 [S55] | Optional screen-reader access to the tile tree |

XML parsing is the easy part. The hard part is the semantic pass that turns elements and traits into the FNV tile graph and evaluates operators with the original ordering [S17][S29]. A generic XML crate gives a tree; it does not give the trait language.

## Parity capture points

The oracle runs the retail game and records observations; raw captures stay outside the repository [S31][S32]. The following points are the minimum needed to prove scripting, UI and localization parity.

### Scripting trace

| Capture | Fields | Why |
| --- | --- | --- |
| Script inventory | Plugin, form ID, editor ID, script type, source hash, bytecode hash, header counts | Proves the same records and the same compiled input |
| Execution | Tick/time, script, block, opcode, arguments, return value, container/reference, stack, error | Proves the VM and command semantics |
| Locals | Index, name, type, value, string bytes, reference form | Proves variable identity and save compatibility |
| Control flow | `if`/`else`/`endif` and `while` decisions, block offsets, recursion depth | Proves branch and loop behaviour |
| Timing | Frame, `GetSecondsPassed`, quest delay, effect elapsed seconds | Proves frame-vs-delay behaviour |
| Errors | Error code, message, script, line | A crash or script error is behaviour too [S31] |

### Quest and event trace

| Capture | Fields | Why |
| --- | --- | --- |
| Quest state | Running, enabled, completed, current stage, stage mask, priority, delay | Proves the quest state machine |
| Stage set | Quest, index, previous stage, repeated flag, conditions, result script, log entry, completion/failure, next quest | Proves `SetStage` ordering [S8][S9] |
| Objective | Index, state, display text, targets | Proves HUD/journal effects [S29] |
| Event | Event type, subject, target, action reference, frame/menu mode, before/after default action, prevented flag | Proves event ordering [S5][S12] |
| Result script | Owner (stage, topic info, effect), caller, recursion depth, completion | Proves immediate/recursive execution [S8][S29] |
| Save/load | Local index values, quest state, effect state | Proves save-baked behaviour [S9][S16] |

### UI trace

| Capture | Fields | Why |
| --- | --- | --- |
| Menu lifecycle | Menu class ID, name, open/close, visible, fading, modal, pause, menu stack | Proves menu flow and stacking [S24][S29] |
| Tile tree | Path, type, name, parent, children, visibility, alpha, depth, position, size, zoom, clipping | Proves the tile graph |
| Traits | Trait ID, numeric value, string value, operator result, dependency edge | Proves the dataflow and operator semantics [S17][S29] |
| Text | String bytes, font slot, glyph indices, line breaks, measured width/height, justify, max lines | Proves text layout [S29] |
| Text substitution | Entity, replacement, GameSetting/INI source, `:LANGUAGE` fallback, icon path, PC token | Proves the replacement chain [S29] |
| Textures | DDS path, atlas entry, UVs, size, zoom mode | Proves image tiles |
| Input | Key/button/axis, mouse position, hover tile, focus tile, click, drag, controller | Proves input routing [S29] |
| HUD state | HUD mode, messages, subtitles, objectives, compass, target, XP/radiation/VATS | Proves the code-driven HUD [S29] |
| Pip-Boy | Tab, open/close, screen texture, knob positions, light, scanlines | Proves the rendered menu [S29] |

### Localization trace

| Capture | Fields | Why |
| --- | --- | --- |
| Locale | Game language, system locale, platform, language-specific asset root | Proves language selection [S29] |
| Plugin mode | Localized flag, string tables loaded, table routing | Proves inline vs external [S25][S26] |
| String lookup | String ID, table, byte offset, raw bytes, decoded text, fallback | Proves byte and encoding behaviour |
| UI string | GameSetting/INI key, `:LANGUAGE` key tried, value, formatting | Proves the UI replacement chain [S29] |
| Asset path | Original path, localized path, platform segment | Proves `ConvertLocalizedString` [S29] |
| Failure | Missing table, missing ID, undecodable byte, missing glyph | Proves the failure mode, not just the happy path |

### Visual frames

Menu and HUD states need fixed-resolution, fixed-aspect frames with explicit tolerances, because text metrics, clipping and fade states are visual [S31]. The capture store stays private; committed tests use synthetic fixtures or the project's own data [S31].

## Open questions

1. **What are the FNV-specific `SCDA` deltas from the documented Oblivion format?** The opcode IDs and the 2-byte stream are known, but the exact argument encoding for every FNV command, the FNV-only opcodes, aliases and expression tags are not fully documented [S16][S29]. Close with a byte-level corpus from the retail game and a disassembler test.
2. **Do we reimplement the compiler or only the VM?** Vanilla records carry source and bytecode. Executing bytecode is enough for parity; compiling source is needed for mod authoring and for matching compiler errors and variable-index allocation [S16][S29]. Decide after the VM.
3. **What is the NVSE scope?** Binary compatibility with existing DLLs, source-level compatibility with NVSE commands, or no NVSE support are three different projects [S13][S15]. UDFs, lambdas, arrays, strings and event handlers are extension semantics, not vanilla [S11][S12].
4. **Which string mode do localized retail releases use?** The ten English 1.4.0.525 plugin headers have the localized flag clear and inline strings; the TES4 format also supports external tables via the localized flag [S25][S26][S59]. Inspect a legal non-English install and record the mode, table names, ids and routing.
5. **What is the encoding policy?** FNV-era string data uses Windows-1252, with undefined bytes and no table marker [S25][S27]. Decide whether to preserve raw bytes for round-trip, how to handle undecodable bytes, and whether to support DBCS/multibyte (the `TileText` flag and tNVSE show the extension path) [S21][S29].
6. **What is the FNT/TEX format contract?** The reference shows a 256-glyph table, up to eight texture pages and per-glyph metrics, but the file layout needs a format page and fixtures [S29]. Font tooling documentation describes the `.fnt`/`.tex` pair and glyph metric editing, but not a complete binary specification [S20].
7. **What are the exact screen units and aspect rules?** The XML uses `screen()`, `parent()`, `sibling()` and `child()` and the menus scale to the view [S17][S29]. The reference has interface/menu scale functions, but the unit convention and aspect behaviour need frame captures.
8. **What is the text replacement precedence?** `&...;` can resolve to control-push text, a global, a PC token, a GameSetting/INI setting, or an icon; `:LANGUAGE` is a fallback [S29]. Capture each branch, including missing keys and case.
9. **What is the uppercase/localization rule?** Some menu labels are set only in English and uppercased only in English; other languages use localized assets or text [S29]. Capture each menu in each language.
10. **What is the save/load contract for scripts and quests?** Locals are indexed and quest stages are save-baked [S9][S16]. Capture old saves, renamed/reordered variables, repeated stages and completed-but-running quests.
11. **Is Scaleform ever in scope?** Vanilla FNV has no SWF path [S22][S23]. If a later decision supports Skyrim/Fallout 4-style mod UIs, Ruffle is the Rust option, but it is a new subsystem with no FNV parity target [S38].
12. **Is accessibility in scope?** A screen-reader view over the tile tree is feasible with `accesskit`, but it is an enhancement, not vanilla parity [S55]. The existence of a third-party screen-reader plugin shows demand, not an original behaviour [S23].

## Sources

All URLs were checked on 2026-12-13. The decompilation reference is used for structure and behaviour only; no decompiled code, comments or identifiers are reproduced here.

- [S1] Bethesda Softworks, *Papyrus Introduction*, Creation Kit wiki. https://ck.uesp.net/wiki/Papyrus_Introduction
- [S2] Fallout Wiki, *Papyrus*. https://fallout.fandom.com/wiki/Papyrus
- [S3] Bethesda Softworks, *Differences from Previous Scripting*, Creation Kit documentation. https://starfield.creationkit.bethesda.net/Differences_from_Previous_Scripting
- [S4] GECK Wiki, *Scripting for Beginners*. https://geckwiki.com/index.php/Scripting_for_Beginners
- [S5] GECK Wiki, *Begin*. https://geckwiki.com/index.php/Begin
- [S6] GECK Wiki, *GameMode*. https://geckwiki.com/index.php/GameMode
- [S7] GECK Wiki, *Quest scripts*. https://geckwiki.com/index.php/Quest_scripts
- [S8] GECK Wiki, *SetStage*. https://geckwiki.com/index.php/SetStage
- [S9] GECK Wiki, *Quest Stages Tab*. https://geckwiki.com/index.php/Quest_Stages_Tab
- [S10] GECK Wiki, *Quest Data Tab*. https://geckwiki.com/index.php/Quest_Data_Tab
- [S11] GECK Wiki, *User Defined Function*. https://geckwiki.com/index.php/User_Defined_Function
- [S12] GECK Wiki, *NVSE Event Handling*. https://geckwiki.com/index.php?title=NVSE_Event_Handling
- [S13] GECK Wiki, *NVSE Opcode Base*. https://geckwiki.com/index.php/NVSE_Opcode_Base
- [S14] xNVSE, *Plugin example: how opcodes work*. https://github.com/xNVSE/NVSE/blob/master/nvse_plugin_example/main.cpp
- [S15] xNVSE, *New Vegas Script Extender README*. https://github.com/xNVSE/NVSE
- [S16] UESP Wiki, *Oblivion Mod:Mod File Format/SCPT*. https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/SCPT
- [S17] GECK Wiki, *Tutorial: Understanding XML*. https://geckwiki.com/index.php?title=Tutorial%3A_Understanding_XML
- [S18] GECK Wiki, *INI Settings* (font slots and defaults). https://geckwiki.com/index.php?title=INI_Settings
- [S19] Nexus Mods, *Installing extra UI fonts using JIP LN NVSE*. https://www.nexusmods.com/newvegas/articles/55000
- [S20] ModDB, *Vanilla UI Plus: Fonts thread* (FNT/TEX tooling and glyph metrics). https://www.moddb.com/mods/vanilla-ui-plus/forum/thread/fonts
- [S21] Nexus Mods, *tNVSE Font Plugin* (FreeType, multibyte, encoding extensions). https://www.nexusmods.com/newvegas/mods/95088
- [S22] FalloutNV Access, *New Vegas port feasibility: the UI system gap*. https://github.com/FalloutAccess/FalloutNVAccess/blob/main/docs/new-vegas-port-feasibility.md
- [S23] FalloutNV Access, *README: Gamebryo XML tiles vs Scaleform/Flash*. https://github.com/FalloutAccess/FalloutNVAccess
- [S24] Nexus Mods Wiki, *HUD-UI-Menu issues*. https://wiki.nexusmods.com/index.php/HUD-UI-Menu_issues
- [S25] ReverseEngineering.wiki, *Format: Bethesda localized strings (STRINGS, DLSTRINGS, ILSTRINGS)*. https://reverseengineering.wiki/index.php/Format:Bethesda_localized_strings_(STRINGS,_DLSTRINGS,_ILSTRINGS)
- [S26] ReverseEngineering.wiki, *Format: Bethesda plugin (ESP, ESM, ESL)*. https://reverseengineering.wiki/index.php/Format:Bethesda_plugin_(ESP,_ESM,_ESL)
- [S27] xEdit, *What's new: string classes and code pages*. https://github.com/TES5Edit/TES5Edit.github.io/blob/master/whatsnew.md
- [S28] Autodesk, *Scaleform Menu Kit architecture*. https://help.autodesk.com/cloudhelp/ENU/Scaleform-Help/scaleform_help/menu_kit/architecture.html
- [S29] Reference reconstruction, `momusdigital/fnv_decomp` (public decompilation). https://github.com/momusdigital/fnv_decomp. Units consulted: script, script runner, script compiler, script header, script output/opcode table, script function info, script locals, quest, quest stage item, quest objective, menu, tile, tile text, font, font data, font manager, interface, interface manager, HUD main menu, Pip-Boy manager, localized-string conversion, Gamebryo 2.2 units and vendored zlib. Readings are hypotheses until confirmed by the oracle [S31].
- [S30] OpenFNV, *CONTRIBUTING.md* (Bevy host, Bevy-free core, dependency licences). https://github.com/harzowl/openfnv/blob/main/CONTRIBUTING.md
- [S31] OpenFNV, *docs/parity/README.md* (oracle, ledger, middleware parity rule). https://github.com/harzowl/openfnv/blob/main/docs/parity/README.md
- [S32] OpenFNV, *docs/parity/oracle-runs.md* (capture rules). https://github.com/harzowl/openfnv/blob/main/docs/parity/oracle-runs.md
- [S33] crates.io, *bevy_ui 0.20.1* (MIT OR Apache-2.0); Bevy, *bevy_ui Cargo.toml* (taffy 0.16). https://crates.io/crates/bevy_ui, https://github.com/bevyengine/bevy/blob/main/crates/bevy_ui/Cargo.toml
- [S34] Bevy, *bevy_text Cargo.toml* (parley, swash) and crates.io, *swash 0.2.10* (Apache-2.0 OR MIT). https://github.com/bevyengine/bevy/blob/main/crates/bevy_text/Cargo.toml, https://crates.io/crates/swash
- [S35] crates.io, *taffy 0.16.1* (MIT). https://crates.io/crates/taffy
- [S36] crates.io, *egui 0.38.0* (MIT OR Apache-2.0). https://crates.io/crates/egui
- [S37] crates.io, *wgpu 31.0.1* (MIT OR Apache-2.0). https://crates.io/crates/wgpu
- [S38] Ruffle, *Ruffle README and licence* (MIT OR Apache-2.0). https://github.com/ruffle-rs/ruffle
- [S39] crates.io, *cosmic-text 0.19.0* (MIT OR Apache-2.0). https://crates.io/crates/cosmic-text
- [S40] crates.io, *parley 0.14.0* (Apache-2.0 OR MIT). https://crates.io/crates/parley
- [S41] crates.io, *fontdb 0.24.0* (MIT). https://crates.io/crates/fontdb
- [S42] crates.io, *ttf-parser 0.25.1* (MIT OR Apache-2.0). https://crates.io/crates/ttf-parser
- [S43] crates.io, *rhai 1.27.0* (MIT OR Apache-2.0). https://crates.io/crates/rhai
- [S44] crates.io, *mlua 0.12.3* (MIT). https://crates.io/crates/mlua
- [S45] crates.io, *wasmtime 51.0.1* (Apache-2.0 WITH LLVM-exception). https://crates.io/crates/wasmtime
- [S46] crates.io, *encoding_rs 0.8.44* ((Apache-2.0 OR MIT) AND BSD-3-Clause). https://crates.io/crates/encoding_rs
- [S47] crates.io, *fluent 0.17.0* (Apache-2.0 OR MIT). https://crates.io/crates/fluent
- [S48] crates.io, *icu 2.4.0* (Unicode-3.0). https://crates.io/crates/icu
- [S49] crates.io, *unic-langid 0.9.6* and *sys-locale 0.3.2* (MIT OR Apache-2.0). https://crates.io/crates/unic-langid, https://crates.io/crates/sys-locale
- [S50] crates.io, *quick-xml 0.42.0* (MIT). https://crates.io/crates/quick-xml
- [S51] crates.io, *roxmltree 0.21.3* (MIT OR Apache-2.0). https://crates.io/crates/roxmltree
- [S52] crates.io, *zerocopy 0.8.66* (BSD-2-Clause OR Apache-2.0 OR MIT). https://crates.io/crates/zerocopy
- [S53] crates.io, *bytemuck 1.25.2* (Zlib OR Apache-2.0 OR MIT). https://crates.io/crates/bytemuck
- [S54] crates.io, *flate2 1.1.11* (MIT OR Apache-2.0) and *miniz_oxide 0.9.1* (MIT OR Zlib OR Apache-2.0). https://crates.io/crates/flate2, https://crates.io/crates/miniz_oxide
- [S55] crates.io, *accesskit 0.25.2* (MIT OR Apache-2.0). https://crates.io/crates/accesskit
- [S56] crates.io, *lyon 1.0.19* (MIT OR Apache-2.0). https://crates.io/crates/lyon
- [S57] crates.io, *rune 0.14.2* (MIT OR Apache-2.0). https://crates.io/crates/rune
- [S58] crates.io, *vello 0.12.1* (Apache-2.0 OR MIT). https://crates.io/crates/vello
- [S59] Retail data inspection, Fallout: New Vegas 1.4.0.525, 2026-12-13: the `TES4` header flags of the official masters and DLC, the absence of a `Data\Strings` directory, and the file names in `Fallout - Misc.bsa`. Read-only; no game files are committed. The inspection found the localized flag clear on the official plugins and 117 distinct XML menu entries with no `.swf` or `.gfx` entries.
