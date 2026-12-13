# Inventory: DLC and subsystem coverage

The reference reconstructs the Fallout: New Vegas 1.4.0.525 executable, not the game's plugins [R2]. This note inventories what that executable covers, separates game-owned code from middleware, and turns each gap into a scoped question. It does not establish behaviour; it sizes the work and names the next decision.

## Decision this unblocks

- **The ledger's scope rule.** Of 68,657 unique functions, 22,001 are game-owned by top-level ownership, 11,086 are third-party middleware, 21,936 are compiler or linker output, and 13,634 are staging or unmapped code without a subsystem. The ledger can adopt those four treatments now, instead of arguing per function later [R1][P1].
- **The meaning of "all official DLC".** The six add-ons add no executable functions of their own. The executable has one 11-function DLC manager; the add-ons are plugins and archives [R1][P2][W1]. DLC parity is therefore plugin and archive loading plus one acceptance scenario per add-on, not six new codebases.
- **Crate ownership.** Each subsystem row below has a boundary and a next question. The crate graph and the object-model prototype can assign owners without reopening the reference [P3].
- **Work order.** DLC mounting, Papyrus and the save format share the critical path because DLC records, scripts and saves all depend on load order and persistent state. Visual middleware can follow behind them.

## How the counts are made

The reference's unit manifest lists 2,989 units and 68,657 unique function addresses [R1]. The reference README reports 70,611 functions in scope; that is the manifest count plus 1,954 exception-handling tails, not a second set of functions [R1][R2]. Ten manifest entries repeat an address, so this note counts unique addresses once.

| Layer | Functions | Share | Treatment |
| --- | ---: | ---: | --- |
| Game-owned named units, by top level | 22,001 | 32.0% | In scope: reproduce behaviour. |
| Middleware: Havok, Gamebryo, SpeedTree, zlib | 11,086 | 16.1% | Replace behind interfaces; match observable behaviour [P1]. |
| Compiler and linker output | 21,936 | 32.0% | Excluded from game scope; classify in the ledger [P1]. |
| Staging: unnamed address blocks | 13,302 | 19.4% | Triage before the ledger can claim completeness. |
| Unmapped | 332 | 0.5% | Triage with staging. |

The game-owned total includes Bethesda's own engine-layer code, not just the game-mode directories. That layer is game-owned because Bethesda wrote it; the third-party Gamebryo, Havok, SpeedTree and zlib code is counted separately [R2][P1].

The Havok tree includes 173 unplaced functions, some of which are game-side listeners rather than Havok library code [R1]. The middleware and game-owned totals can therefore move by up to 173 after triage. The same caveat applies to the 13,302 staging functions, which may contain either.

Subsystem counts below are lower bounds. Each function is assigned once, by its unit's primary responsibility. A unit that spans two subsystems is counted once. The 9,920 game-owned functions in cross-cutting units and the 13,634 staging or unmapped functions are not distributed across the rows.

## DLC inventory

Six add-ons were released: four story add-ons with new maps, and two item packs [W1][W2]. The Ultimate Edition bundles all of them [F1]. The reference is source-only and its manifest lists no DLC content units, so the content descriptions come from public documentation [R1][R2][W1][F1]. No add-on has a unit of its own; the executable-unit column is zero for every row [R1].

| Add-on | Release | Content surface | Executable units | Engine surface | Parity risk | Next question |
| --- | --- | --- | ---: | --- | --- | --- |
| Dead Money | 2010-12-21 Xbox Live; 2011-02-22 PSN and Steam [W1] | Sierra Madre map; toxic cloud, speaker-triggered collars, invincible holograms, new weapons and NPCs [W1] | 0 | Hazard volumes, scripted death, non-killable actors, interior and exterior cells | High: hazard and collar timing are script-visible, and a wrong tick kills the player | Which hazards are engine systems and which are only scripts? |
| Honest Hearts | 2011-05-17 Xbox Live; 2011-05-18 Steam; 2011-06-02 PSN [W1] | Zion map; four tribes, quests, new weapons, NPCs and outfits [W1] | 0 | Exterior terrain and LOD, weather, flora, factions, dialogue | High: outdoor terrain and weather expose LOD and streaming differences | Which Zion features are base-engine systems and which are DLC-specific records? |
| Old World Blues | 2011-07-19 [W1] | Big MT map; roboscorpions, teleportation, new enemies and weapons, a new trait and level cap increase [W1][F1] | 0 | Scripted effects, teleport, traits, level cap, creatures | High: the level cap and trait change global progression and save state | How is the DLC level cap applied, stored and restored? |
| Lonesome Road | 2011-09-20 [W1] | The Divide map; warheads, tunnelers, marked men, level cap increase [W1][F1] | 0 | Scripted world changes, radiation zones, creatures, persistent state | High: launched warheads change the world and must survive a save | Which world changes persist, and in what order are they applied? |
| Gun Runners' Arsenal | 2011-09-27 [W1] | Unique weapons, weapon mods, ammunition types, recipes and challenges [W1] | 0 | Item mods, recipes, challenge tracking | Medium: item-mod and challenge state is easy to under-model | Do GRA records use only the base item, recipe and challenge systems? |
| Courier's Stash | 2011-09-27 [W1] | The Caravan, Classic, Mercenary and Tribal pre-order packs [W1] | 0 | Plugin loading, inventory grants | Medium: four pack plugins change load order and FormID indices [P2] | How are the four packs discovered, ordered and granted? |

Each story add-on raises the level cap by five, to a maximum of 50 with all four installed [F1]. That is executable behaviour driven by loaded content, not data-only content, so it belongs in the DLC acceptance matrix.

### The shared DLC manager

The manifest has one DLC-named unit: an 11-function platform utility in the system-utilities layer [R1]. Its functions cover availability queries, installed-package enumeration, package mounting and a marketplace prompt [R1]. That is the executable's only add-on-specific surface; plugin and archive loading live in the shared engine code.

The boundary is the platform marketplace. A Linux or Windows build must discover and mount the same packages without a marketplace callback. The parity risk is mount order: the high byte of a FormID is the load-order index [P2], so a different order changes every DLC reference and every save that contains one. The next question is what determines order: plugin master declarations, installation discovery, or the marketplace callback.

## Subsystem inventory

Counts are functions in named units from the manifest [R1]. "Game" includes Bethesda's engine-layer wrappers; middleware is called out separately. The reference's middleware credits name Gamebryo 2.6, Havok 7.1.0, SpeedTree, FaceGen and zlib 1.2.1 [R2].

| Subsystem | Functions | Middleware boundary | Parity risk | Next question |
| --- | ---: | --- | --- | --- |
| Papyrus | 1,138 game | None. The VM, compiler, run manager and native functions are game-owned; scripts are plugin data [R1]. | High: stack limits, latent calls, native-function behaviour and script persistence are observable and save-visible. | Which VM behaviours are observable, and which native functions are runtime rather than editor-only? |
| Save | 602 game | zlib compresses the stream; Havok supplies serialized physics state [R1][R2]. | High: FormID remapping, script state and DLC load order decide whether a save loads. | Must saves be byte-identical, or is round-trip plus a retail load the acceptance test? (Owned by #20.) |
| Audio | 502: 238 game, 264 Bethesda audio layer | DirectSound 8 output, Ogg Vorbis decode and Bink playback appear in the manifest; no FMOD-named units [R1]. | Medium: 3D attenuation, radio streaming, lip sync and codec output are perceptual but testable. | Which layer owns parity: the Bethesda audio manager, the OS mixer, or the codec? (Owned by #10.) |
| Animation | 406: 383 game, 23 Gamebryo | Gamebryo animation supplies 23 helpers; Havok animation and ragdoll are separate [R1]. | High: blend order, sequence events and first-person skeletons are timing-sensitive; ragdolls cross into physics. | What is the observable animation contract: pose per tick, event timing, or final frame? |
| UI | 2,698: 2,364 game, 334 Bethesda menu layer | No unit or symbol in the manifest names Scaleform or GFx; if the runtime is present it is inside the unclassified blocks [R1]. | High: menu state, input focus and SWF compatibility affect every screen and every DLC prompt. | Is Scaleform in the unclassified functions, and must we run SWF and ActionScript or re-author the menus? |
| Localization | 20 game, plus 2 language and string-conversion utilities in cross-cutting code | None. String tables and fonts are assets [R1]. | Medium: token expansion, encoding, font fallback and missing-key behaviour differ by language. | Where are string tables loaded, and how are `$` tokens expanded and fonts chosen? |
| FaceGen | 320 game | The proprietary FaceGen core has no library units in the manifest; only a 3-function SDK helper unit appears [R1][R2]. | High: face generation and morphing are visual, race- and gender-dependent, and partly outside the reference. | Can we reproduce faces from morph data without the FaceGen SDK, and what is the visual tolerance? |
| SpeedTree | 864: 306 game, 74 Bethesda shader, 484 SpeedTree | SpeedTree core is 484 functions and is replaced, not translated [R1][R2]. | Medium: tree geometry, billboards, wind and LOD are visual but bounded by captures. | Replace SpeedTree with a custom vegetation renderer, and what is the tree and LOD tolerance? |
| Havok | 6,160: 199 game, 40 Bethesda, 5,921 Havok tree | Havok 7.1.0 core is 5,921 functions, including 173 unplaced functions that may be game-side; the game-side listeners and utilities are 239 [R1][R2]. | High: character control, collision filters, ragdolls, projectiles and determinism decide gameplay outcomes. | Which Havok behaviours are observable, and what tolerance does the replacement need? (Owned by #8 and #9.) |
| Gamebryo | 4,590 middleware core (4,613 total, 23 under Animation) | Gamebryo 2.6 core; Bethesda's 2,245-function engine layer is game-owned and distributed across the other rows and the cross-cutting remainder [R1][R2]. | High: scene graph, NIF loading, D3D9 rendering, shaders and particles are the largest replacement surface. | Which Gamebryo services are observable, and which are replaced by Bevy and wgpu? (Owned by #4 and #6.) |
| Terrain | 280 game | Gamebryo scene nodes draw it; Havok height fields collide with it [R1]. | High: height generation, LOD seams, precombined meshes and collision decide both looks and movement. | Is terrain built from height-field records, precombined meshes, or both, and where are LOD seams allowed? |
| AI | 4,053 game, including 1,047 pathfinding | Navmesh data and Havok collision queries; the decision logic is game-owned [R1]. | High: process tick order, packages, detection and navigation are deterministic and save-visible. | What is the AI tick order, and which package and navmesh behaviours are deterministic? |
| Combat | 1,193 game, including 3 VATS shader functions | Havok handles projectile and ragdoll physics; damage formulas are game-owned [R1]. | High: damage order, hit resolution, VATS and projectile physics decide outcomes. | What is the damage pipeline order, and where does Havok collision end and game hit resolution begin? |
| Quests | 80 game | None. Quests are records, scripts and UI [R1]. | Medium: stage, objective and alias state must survive saves and DLC load order. | How are quest stages, objectives and aliases persisted and restored? |
| Dialogue | 193 game, including 1 platform dialog utility | Voice assets go through audio; lip sync is game-owned; the menu is UI [R1]. | Medium: conditions, voice resolution, camera and subtitles cross three subsystems. | How are dialogue conditions evaluated, and how are voice assets and lip sync resolved? |
| Cross-cutting game core | 9,920 game | Object model, world and cells, rendering, magic, main loop and I/O; mixed boundaries [R1]. | High: forms, references, cells and extra data are the substrate every other row depends on. | Which object-model operations are observable, and how do forms and references map to Bevy entities? (Owned by #4.) |

Save, audio and Havok already have owners in the map: #20 for the save format, #10 for audio and video, and #8 and #9 for Havok [P3]. They appear here so the inventory is complete, not to duplicate work. Localization is the thinnest row: the manifest has no dedicated loader, so text lives in form components, string tables and UI fonts, and the localization ticket is really a text-pipeline ticket.

### What the table does not cover

The 9,920 cross-cutting row above is the game-owned part of this remainder; it is not a second count. These layers are not distributed across the subsystem rows.

| Remainder | Functions | Why it matters |
| --- | ---: | --- |
| Staging | 13,302 | Address-named blocks with no subsystem. They may contain game code, middleware or already-counted functions; until they are classified, every subsystem count is a lower bound. |
| Unmapped | 332 | Functions the reference has not placed in a unit. Same treatment as staging. |
| Generated | 21,936 | Compiler and linker output. It is not gameplay, but the ledger still needs an explicit exclusion rule. |

The staging share is the main obstacle to a complete ledger. Nineteen percent of the executable has no subsystem name, and the manifest offers no way to tell whether a staged block is game code, middleware or duplicate coverage.

The DLC critical path is plugin and archive loading, then package discovery and mount order. No add-on scenario can run until a DLC master and its archives load, and no DLC save can round-trip until mount order is fixed.

## Proposed ticket set

Existing tickets already own parts of this map: #2 the ledger, #3 the oracle, #4 the object model, #6 and #7 the renderer, #8 and #9 Havok, #10 audio and video, #11 scripting, UI and localization, and #20 the save format [P3]. The tickets below are the gaps or the splits those tickets need. They are proposals for the map, not issues to create unilaterally.

| Proposed ticket | Kind | Answers | Depends on |
| --- | --- | --- | --- |
| Plugin and archive loading for base game and DLC | `wayfinder:task`, `scope:formats` | Read masters and archives, resolve masters, and expose records and assets to one pipeline for base game and add-ons. | #2 |
| DLC package discovery, mount order and FormID assignment | `wayfinder:grilling`, `scope:formats`, `scope:game` | What discovers DLC, what fixes load order, and how is the FormID index assigned without a marketplace? | #1, #2, plugin loading |
| DLC acceptance matrix | `wayfinder:task`, `scope:game` | One oracle scenario per add-on, including level cap, hazards, terrain, warheads, item packs and four-plugin load order. | #3, DLC package ticket |
| Papyrus runtime contract | `wayfinder:research`, `scope:script` | VM semantics, native functions, latent calls, stack limits and script persistence. | #11, #2 |
| Papyrus compiler in or out of runtime scope | `wayfinder:grilling`, `scope:script` | Is the compiler reachable at runtime, and does it get ledger rows or an exclusion? | Papyrus runtime ticket |
| Scaleform boundary and SWF compatibility | `wayfinder:research`, `scope:ui` | Where is the UI runtime, and do we run SWF and ActionScript or re-author menus? | #11 |
| Localization: string tables, tokens and fonts | `wayfinder:research`, `scope:ui`, `scope:game` | Loader location, token expansion, encoding, font fallback and language matrix. | #11 |
| FaceGen replacement boundary | `wayfinder:research`, `scope:assets`, `scope:game` | Can morph data reproduce faces without the SDK, and what is the visual test? | #4 |
| SpeedTree and vegetation replacement | `wayfinder:prototype`, `scope:render`, `scope:assets` | A tree, billboard, wind and LOD prototype compared with captures. | #6 |
| Animation and ragdoll contract | `wayfinder:research`, `scope:game`, `scope:physics` | Tick order, blend and event timing, first-person skeleton, and the Havok ragdoll split. | #8, #9 |
| Terrain, LOD and precombined meshes | `wayfinder:research`, `scope:render`, `scope:game` | Terrain source of truth, LOD rules, seam policy and collision ownership. | #4, #6 |
| AI and navigation parity | `wayfinder:research`, `scope:game` | Process order, package behaviour, detection and navmesh contract. | #4, #8 |
| Combat and damage parity | `wayfinder:research`, `scope:game` | Damage pipeline order, hit resolution, VATS, and the Havok boundary. | #4, #9 |
| Quests, dialogue and script persistence | `wayfinder:research`, `scope:game`, `scope:script` | Quest and dialogue state model, alias persistence and save round-trip. | #3, #20 |
| Gamebryo observable-behaviour audit | `wayfinder:task`, `scope:engine` | A list of Gamebryo services with an owner and a replacement decision for each. | #4, #6 |
| Ledger classification of generated, staging and middleware | `wayfinder:task`, `scope:build` | Rules and counts for the 21,936 generated, 13,302 staging and 11,086 middleware functions. | #2 |

The DLC tickets come first. They decide whether the project can load a DLC plugin and reproduce one DLC screen before the subsystem tickets spend effort on visual or gameplay parity.

## Open questions

1. Where is Scaleform? No unit or symbol in the manifest names it, so the UI runtime is either inside the staging blocks or absent from the reconstruction [R1].
2. What is inside the 13,302 staging functions? Until they are triaged, no subsystem count can be called complete.
3. Must a save be byte-identical, or is round-trip plus a load in the retail game sufficient? The answer changes the save ticket's exit test.
4. What fixes DLC load order: master declarations, installation order, or the marketplace callback? The answer fixes every FormID high byte and every DLC save.
5. How many Papyrus scripts and native calls do the add-ons add? The reference does not contain DLC data, so this needs an inventory of the DLC plugins, kept outside the repository.
6. Is the Papyrus compiler reachable at runtime, or is it editor-only? The reference contains compiler functions, but presence is not reachability [R1].
7. Can FaceGen be reproduced from morph data alone, or does the missing SDK core make visual parity impractical?
8. Does SpeedTree need frame-level visual parity, or only silhouette, density and LOD behaviour?
9. Which Havok behaviours are observable enough to test: ragdolls, character control, projectile collision, or all three?
10. Does "all official DLC" mean the six add-ons only, or also the four pre-order plugins separately from Courier's Stash?
11. Which languages are in scope, and are their string tables and fonts part of the retail installation we can test?
12. Can the oracle run DLC scenarios without committing plugin data or captures? The parity policy says captures stay outside the repository, but the DLC test plan needs an explicit data-handling rule [P1].

## Sources

- [R1] `momusdigital/fnv_decomp`, unit manifest `build/units.json` (read 2026-12-13): unit, function and byte totals; per-unit function lists; the 11-function DLC utility; middleware component counts. <https://github.com/momusdigital/fnv_decomp/blob/main/build/units.json>
- [R2] `momusdigital/fnv_decomp`, README: the 1.4.0.525 target, the 70,611 in-scope function count, and the Gamebryo 2.6, Havok 7.1.0, SpeedTree, FaceGen and zlib 1.2.1 credits. <https://github.com/momusdigital/fnv_decomp>
- [P1] OpenFNV, [`docs/parity/README.md`](../parity/README.md): the oracle rule, middleware parity and the ledger's scope values.
- [P2] OpenFNV, [`GLOSSARY.md`](../../GLOSSARY.md): DLC, plugin, master, load order and FormID definitions.
- [P3] OpenFNV, [map issue #1](https://github.com/harzowl/openfnv/issues/1): destination, in-scope middleware and the existing child tickets.
- [W1] Wikipedia, "Fallout: New Vegas downloadable content": the six add-ons, release dates, content summaries and the four pre-order packs. <https://en.wikipedia.org/wiki/Fallout:_New_Vegas_downloadable_content>
- [W2] Wikipedia, "Fallout: New Vegas": six pieces of downloadable content, including four story add-ons. <https://en.wikipedia.org/wiki/Fallout:_New_Vegas>
- [F1] Fallout Wiki, "Fallout: New Vegas DLC": four story add-ons, two item packs, level cap increases and the Ultimate Edition. <https://fallout.wiki/wiki/Fallout:_New_Vegas_DLC>
