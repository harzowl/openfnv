# Content inventory and verification matrix

Research ticket #187. This page inventories the shipped content units for the base game and every official add-on, then assigns each area the verification method that can prove parity.

The counts are a read-only static scan of one retail install on 2026-12-09, cross-checked against public documentation. No runtime oracle run, image capture, audio capture or manual oracle run was made for this ticket. A count is an `[observed]` data fact, not evidence of runtime behaviour. Public facts are `[documented]`. Classifications and unconfirmed claims are `[hypothesis]`. The local decompilation was not used for this page; no decompilation lead is cited.

The acceptance method is defined once in [acceptance.md](acceptance.md). This page assigns methods and counts; it does not restate tolerances, layers or the oracle protocol. Format facts live in [../formats/](../formats/); this page does not restate record layouts.

## Scope

In scope:

- The base game.
- The six official add-ons: Dead Money, Honest Hearts, Old World Blues, Lonesome Road, Gun Runners' Arsenal and Courier's Stash.
- The four pre-order item packs: Caravan, Classic, Mercenary and Tribal.
- The shipped assets, menus, audio, voice and lip files that belong to those plugins.

Courier's Stash is a compilation of the four pre-order packs [documented: Fallout Wiki, Courier's Stash]. In the scanned install the four packs ship as separate plugins and no separate Courier's Stash plugin or archive was observed [observed]. Its content is therefore the four packs; see hypothesis H4.

Out of scope: third-party mods, NVSE plugins, original save compatibility, creation tools and storefront integration. Localisation is not covered by this scan; the install exposes one content set and the shipped-language matrix remains #171.

## What counts as a content unit

A content unit is one shipped definition or asset the engine can resolve:

- A form record, such as a worldspace, cell, quest, item, actor, perk, challenge, recipe, leveled list or encounter zone.
- A placed reference in a cell, such as a static, actor or creature reference.
- A dialogue response, a script body, a sound or music definition, a menu, or an asset file.

Counts are definitions, not runtime instances. A quest record is one quest definition, not one playable quest. An NPC record is one actor definition, not one spawned actor. Placed references are counted separately from their base forms. Assets are indexed from archive tables, not decoded.

Two counts are used:

- `raw` counts every record in every plugin, including overrides.
- `unique` resolves each FormID to its origin plugin and keeps the last definition in the declared load order. It counts final forms, not overrides.

The declared order is base game, Dead Money, Honest Hearts, Old World Blues, Lonesome Road, Gun Runners' Arsenal, Caravan, Classic, Mercenary, Tribal. This is the release order, not a promise about a machine's `Plugins.txt` [hypothesis: unique counts depend on this order].

## Method and limits

The plugin census:

- Parses the `TES4` header, master list, groups and record headers.
- Counts record signatures at every group depth.
- Parses selected subrecords for quest stages and objectives, dialogue responses, perks, challenges, recipes, leveled-list entries, encounter-zone links, script headers and script data.
- Inflates a compressed record only when that record is one of the selected types. Payloads are not otherwise decoded.
- Resolves FormID high bytes through each plugin's `MAST` list.

The asset census:

- Parses the BSA index tables, folder records and name tables.
- Counts files by extension and sums the declared on-disk sizes.
- Hashes a sorted `(folder, file, size)` listing per archive.
- Does not decode NIF, DDS, KF, SPT, LIP, OGG, WAV, XML or any other payload.

Hashes:

- Each plugin has a SHA-256 content hash.
- Each add-on has an archive-set hash over its sorted archive content hashes and listing hashes.
- One global scan fingerprint covers the plugin and archive hashes.
- No host path, install path, plugin path, archive path or data path is recorded.

Limits:

- One install and one content set. A patched, repacked or localised install will produce different hashes and may produce different counts.
- Static data only. The census proves what ships, not what the runtime does with it.
- The `unique` count is only as good as the declared load order.
- Archive counts are union counts. A file path that exists in two archives is counted twice; the winner is an archive-precedence question for #172.

## Shipped add-ons and scan fingerprints

`Records` is the raw record count for that plugin. `Archives` is the number of BSA files scanned for that add-on. `Files` is the number of files in those archives. `Bytes` is the sum of declared on-disk file sizes.

| Add-on | Role | Records | Archives | Files | Bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| Base game | Base master plus six content archives | 465,016 | 6 | 153,786 | 5,666,979,347 |
| Base patch | Patch archive, no plugin | 0 | 1 | 86 | 17,246,071 |
| Dead Money | Story add-on | 40,084 | 2 | 7,353 | 463,575,306 |
| Honest Hearts | Story add-on | 36,201 | 2 | 6,812 | 407,426,224 |
| Old World Blues | Story add-on | 52,683 | 2 | 7,780 | 747,600,208 |
| Lonesome Road | Story add-on | 34,988 | 2 | 5,858 | 795,699,060 |
| Gun Runners' Arsenal | Item, mod, ammo, recipe and challenge add-on | 778 | 2 | 454 | 132,265,079 |
| Caravan Pack | Pre-order item pack | 7 | 1 | 11 | 4,234,506 |
| Classic Pack | Pre-order item pack | 19 | 1 | 19 | 8,444,285 |
| Mercenary Pack | Pre-order item pack | 7 | 1 | 5 | 1,834,968 |
| Tribal Pack | Pre-order item pack | 5 | 1 | 13 | 5,839,338 |
| Courier's Stash | Logical bundle of the four pre-order packs | 0 | 0 | 0 | 0 |
| **Total** | | **629,788** | **21** | **182,177** | **8,251,144,392** |

The base game's six archives are the mesh, two texture, sound, voice and misc archives. The patch archive is counted separately. One 83-byte archive-invalidation marker and the local cache directory are excluded from all counts.

The `Courier's Stash` row has no plugin or archive in this install. Its content is counted under the four pack rows. If another install ships a distinct plugin or archive, this row must be re-scanned; see open decision 3.

### Content hashes

These hashes identify the scanned install. They are not a claim that every retail install is identical.

| Add-on | Plugin SHA-256 | Archive-set SHA-256 |
| --- | --- | --- |
| Base game | `50991d36804b7d1e70df1afd7471b72f0e29d1b456ee2516a9717c002564e7c1` | `2ece560ad4fd386636f33e2335d9db88d58d7a11146e9976a01111fc6772bda8` |
| Base patch | n/a | `6d8e1eafb570045fef7a43644af4bc7472c730afc992b6fb68b74a4d96037938` |
| Dead Money | `31ede9c21ae6960ec868bf60879c602bf7a13879b2f47e7cfd1ac30b4d4de329` | `1eb9935b716907fb532f49863c7978553073f485e68140959cd674a004d42ff3` |
| Honest Hearts | `4341d1a35eaac7d9e7097ebac8f31a13264ca6dcb33443408bd97e5ddd5d8368` | `3593837cd620a89b8ab05fe1781f19bb8fcefe5c4c6255c68fed4529e0965d78` |
| Old World Blues | `fd6cc6e582582ec035277150e106d12b6d78c7c60cbb506545e06d1fa7212295` | `2f2a302f912ab8779ddac61033c7f2deb37f3d91ad3aace6227760a57175781f` |
| Lonesome Road | `41bf457c1ed313834407840d2b60447f74264e33b372590454ead8ac663b0516` | `73859e203f5ab3597d49844e10103cc3f3654d1c3fa223426b1dba8b98d37ad2` |
| Gun Runners' Arsenal | `aee27930699494f0626d24a3a8ae947fe447e33edc0ed46762e54faab4c05a1e` | `ebc13911feaa319005c0fd3d9f4a608c62ddaaf678a71c5ccf9b9d3861597e28` |
| Caravan Pack | `0473cff52d375a77d6585f203a914445fa5a9e6ba726818aa7d8d48cb177ec82` | `d991e70736ec04c95b3fbddce27ccda7ad99c11a261312363118ef0784806aed` |
| Classic Pack | `3b31928dfdac46028f2e12f25b0dbdd0e809d4d74ac04fb7783e0063e912760b` | `c71b0f662f9dcaa4470e187a10fc97a0e469a69044a8577cfe1bbbba68b67dd6` |
| Mercenary Pack | `73e76bcadbf326818af7b58c315773a2d86fe3a8186a778e84a68916cb830c59` | `ce158eac8aefddbfac282d6ba2deb75402d7633ce72f893577a17f9023e5a421` |
| Tribal Pack | `342f42ce9835f57ee19be09f12ad0ba2c6182e86740338202fcea9011d62f328` | `e74aad2a8a2cba12fffcb14b1df84ce56564d4e31d34b1fc3dcc615c8357d753` |

Global scan fingerprint over the ten plugin hashes and twenty-one archive hashes:

`a773a647c5801625b8e8a280387e5621d5002a30f253bcefb4fcfc956523a80d`

## Headline counts

| Area | Raw | Unique | Sub-units and notes |
| --- | ---: | ---: | --- |
| Worldspaces | 41 | 33 | 32 own exterior cells; 39 have a display name; 1 unique world owns no exterior cells |
| Cells | 44,592 | 44,517 | 516 interior, 44,076 exterior; 1,043 have an editor ID; 513 have a display name |
| Placed references | 420,066 | 419,409 | Plus 3,957 actor references and 3,804 creature references; 7,761 actor/creature refs total |
| Quests | 642 | 640 | 513 named; 1,423 stage entries; 1,479 objectives; 2,084 conditions |
| Dialogue topics | 21,560 | 21,298 | 21,522 named; 28,933 info records; 37,447 responses |
| Scripts | 3,715 | 3,707 | 1,919,116 compiled bytes; 3,715 source records; 2,408 `SCRI` attachments in selected records |
| Weapons | 506 | 496 | Gun Runners' Arsenal contributes 43 |
| Armor | 489 | 489 | Pre-order packs contribute 4 |
| Ammunition | 145 | 145 | Gun Runners' Arsenal contributes 27 |
| Aid, books and ingredients | 279 | 254 | 251 ingestibles, 27 books, 1 ingredient |
| Keys and notes | 1,538 | 1,538 | 313 keys, 1,225 notes |
| NPCs | 4,222 | 4,220 | 3,775 named; 4,888 AI packages |
| Creatures | 2,238 | 2,235 | 31 races; 3,804 creature references |
| Perks and traits | 259 | 257 | 16 traits: 10 base, 6 Old World Blues; Gun Runners' Arsenal adds 1 perk |
| Challenges | 184 | 184 | Base 105; Gun Runners' Arsenal 21 |
| Recipes | 291 | 291 | 651 ingredients; 336 outputs; 156 conditions |
| Leveled lists | 4,315 | 4,315 | 3,481 item, 397 character, 437 creature; 21,178 entries |
| Encounter zones | 28 | 28 | 114 cells and 2 worldspaces link to a zone |
| Sounds and music | 3,705 | 3,675 | 3,676 sounds, 29 music tracks; 155 voice types |
| Menus and messages | 3,208 | 3,208 | 121 menu XML files, 1,567 messages, 283 load screens, 1,225 notes, 12 menu icons |
| Assets | 182,177 | 182,177 | 20,746 NIF, 26,907 DDS, 5,014 KF, 10 SPT, 60,702 LIP, 63,575 OGG, 4,638 WAV |

`Unique` for assets is the archive file count; no archive winner map was built, so duplicate paths across archives are not collapsed.

## Per-add-on coverage

`Packs` is the sum of Caravan, Classic, Mercenary and Tribal. `Total` includes all rows. `Traits` is the subset of perks with the trait bit. `LVL*` is `LVLI` + `LVLN` + `LVLC`.

| Unit | Base | Dead Money | Honest Hearts | Old World Blues | Lonesome Road | GRA | Packs | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Worldspace records | 14 | 11 | 2 | 4 | 10 | 0 | 0 | 41 |
| Cells | 30,497 | 738 | 4,122 | 4,233 | 4,999 | 3 | 0 | 44,592 |
| Interior cells | 388 | 27 | 23 | 57 | 18 | 3 | 0 | 516 |
| Exterior cells | 30,109 | 711 | 4,099 | 4,176 | 4,981 | 0 | 0 | 44,076 |
| Placed references | 307,710 | 31,927 | 22,508 | 37,641 | 20,176 | 104 | 0 | 420,066 |
| Actor and creature refs | 6,385 | 217 | 431 | 388 | 325 | 15 | 0 | 7,761 |
| Quests | 436 | 57 | 55 | 64 | 24 | 1 | 5 | 642 |
| Dialogue topics | 18,215 | 1,267 | 628 | 865 | 575 | 10 | 0 | 21,560 |
| Dialogue infos | 23,247 | 2,151 | 1,238 | 1,620 | 667 | 10 | 0 | 28,933 |
| Scripts | 2,576 | 347 | 239 | 278 | 242 | 28 | 5 | 3,715 |
| NPCs | 3,816 | 34 | 170 | 100 | 102 | 0 | 0 | 4,222 |
| Creatures | 1,578 | 77 | 96 | 346 | 141 | 0 | 0 | 2,238 |
| Perks | 176 | 17 | 10 | 31 | 24 | 1 | 0 | 259 |
| Traits | 10 | 0 | 0 | 6 | 0 | 0 | 0 | 16 |
| Challenges | 105 | 19 | 7 | 21 | 11 | 21 | 0 | 184 |
| Recipes | 105 | 77 | 32 | 29 | 30 | 18 | 0 | 291 |
| Leveled lists | 3,446 | 126 | 300 | 118 | 194 | 131 | 0 | 4,315 |
| Encounter zones | 17 | 6 | 3 | 1 | 1 | 0 | 0 | 28 |
| Sounds | 3,190 | 129 | 62 | 163 | 111 | 21 | 0 | 3,676 |
| Music tracks | 20 | 2 | 4 | 1 | 2 | 0 | 0 | 29 |
| Voice types | 100 | 6 | 16 | 28 | 5 | 0 | 0 | 155 |

The Gun Runners' Arsenal deltas are consistent with its public description: 43 weapons, 41 weapon mods, 27 ammunition types, 23 projectiles, 19 ammunition effects, 18 recipes and 21 challenges, plus the Mad Bomber perk [documented: Bethesda Support; observed].

## Verification matrix

Method codes:

- `D` — data comparison at L0. Canonical record graph, FormID resolution, load-order winners and asset hashes. This is the only method that proves shipped definitions.
- `P` — scripted playthrough at L3/L5. Engine-neutral start state, semantic actions, checkpoints and event/state comparison.
- `I` — image capture at L4. Fixed state, camera, pose, field of view, time, weather and presentation; image metrics and a failing control.
- `A` — audio capture at L4. Cue identity, order, multiplicity, onset, duration, gain and envelope.
- `M` — manual oracle run at L5. A recorded retail observation for a path that cannot yet be expressed as an engine-neutral state. It is evidence only when recorded with the oracle-run fields.

Primary method in bold; supporting methods in parentheses. Oracle class is the authority the scenario must name. Current coverage is what this ticket actually established.

| Area | Primary | Supporting | Oracle class | What the method proves | Current coverage | Main unknown |
| --- | --- | --- | --- | --- | --- | --- |
| Worldspaces | **D** | I, P, M | documented, runtime | Every worldspace form, parent link, grid bounds and cell ownership | 41 records, 33 unique, 32 with cells; hashes | Which worldspaces are playable versus test, holder or LOD |
| Cells and references | **D** | I, P, M | documented, runtime | Cell tree, interior/exterior split, reference placement and enable state | 44,592 cells, 420,066 refs; counts only | Playable cell subset, streaming boundaries, reference overrides |
| Terrain and world support | **D** | I, M | documented, runtime | Landscape presence, navmesh, regions, weather, climate and water definitions | 42,474 LAND, 6,139 NAVM, 319 REGN, 98 WTHR | Whether every cell's terrain and world systems resolve identically |
| Quests | **P** | D, M | runtime | Stage graph, objectives, conditions and checkpoint outcomes | 642 quests, 1,423 stages, 1,479 objectives | Which quests are player-visible; every branch and ending |
| Dialogue | **P** | D, A, I, M | runtime | Topic selection, conditions, responses, results and voice | 21,560 topics, 28,933 infos, 37,447 responses | Condition/result matrix; shared and conditional responses; voice pairing |
| Scripts | **P** | D, M | runtime, documented | Script-visible effects, ordering and timing | 3,715 scripts, 1,919,116 bytes, 2,408 `SCRI` refs | Total inline script set; VM semantics; block order |
| Items | **D** | P, I, A, M | documented, runtime | Every item form, stats, mods, recipes and leveled-list membership | 506 weapons, 489 armor, 145 ammo, 604 misc | Equip, use, damage, condition and economy behaviour |
| Actors and creatures | **D** | P, I, A, M | documented, runtime | Every actor/creature form, race, template, faction and package | 4,222 NPCs, 2,238 creatures, 31 races | AI, combat, detection, dialogue and appearance |
| Perks and traits | **D** | P, M | documented, runtime | Perk definitions, ranks, conditions, entry points and trait flags | 259 perks, 16 traits, 371 entries | Entry-point semantics, stacking and caps |
| Challenges | **P** | D, M | runtime | Progress, thresholds, completion, rewards and Pip-Boy state | 184 challenges; definitions only | Which stat hooks, scripted increments and achievements fire |
| Recipes | **D** | P, I, M | documented, runtime | Ingredients, outputs, categories, skill requirements and visibility | 291 recipes, 651 ingredients, 336 outputs | Crafting menu behaviour and condition evaluation |
| Leveled lists | **D** | P, M | documented, runtime | List membership, levels, counts and flags | 4,315 lists, 21,178 entries | Draw distribution, level scaling and seed controllability |
| Encounter zones | **D** | P, M | documented, runtime | Zone membership, minimum level, reset and ownership | 28 zones, 114 cell links, 2 worldspace links | Spawn placement, respawn timing and zone-level calculation |
| Audio | **A** | D, M | runtime | Cue schedule, identity, order, envelope and mix | 3,676 sounds, 29 tracks, 155 voice types, 129,170 audio/lip files | Loop points, attenuation, priority, voice/lip pairing and mix |
| UI | **I** | D, P, M | runtime | Menu layout, HUD state, transitions, input and text | 121 menu XML, 9 fonts, 1,567 messages, 283 load screens | Every menu flow, focus state, scaling and localisation |
| Assets | **D** | I, A, M | documented, runtime | Archive listing, path, size, hash and decoded form | 182,177 archive files; index only | Archive winners; NIF/DDS/KF/SPT/LIP decode and presentation |
| Settings and globals | **D** | P, M | documented | GMST and GLOB definitions and consumers | 650 GMST, 255 GLOB | Full INI/GMST precedence and consumer map; owned by #171 |
| Factions, packages and AI | **D** | P, M | documented, runtime | Faction, package and AI definition graph | 772 factions, 4,888 packages | Runtime AI choices, schedules and detection |

No row has a passing acceptance scenario from this ticket. The matrix says what must be run; the counts are the starting coverage for L0.

## Worldspaces and cells

`Class` is a census classification, not shipped metadata. `test` and `holder` are clearly non-playable. `duplicate/LOD candidate` is a hypothesis. All other rows are playable candidates. `Key` is the shipped editor ID, included only to disambiguate duplicate display names; it is a game-data fact, not an implementation identifier.

| Worldspace | Key | Add-on | Class | Cells | Refs |
| --- | --- | --- | --- | ---: | ---: |
| Mojave Wasteland | `WastelandNV` | Base game | root | 16,445 | 149,093 |
| Big MT | `NVDLC03BigMT` | Old World Blues | root | 4,097 | 16,488 |
| Lucky 38 | `Lucky38World` | Base game | child of Mojave Wasteland | 4,097 | 1,798 |
| Mojave Wasteland | `WastelandNVmini` | Base game | child (duplicate/LOD candidate) | 4,097 | 6,426 |
| The Divide | `NVDLC04DivideVistaWorld` | Lonesome Road | root | 4,097 | 712 |
| The Strip | `TheStripWorldNew` | Base game | child of Mojave Wasteland | 4,097 | 1,804 |
| Zion Canyon | `NVDLC02ZionCanyon` | Honest Hearts | root | 4,097 | 15,414 |
| TestMap01 | `TestMap01` | Base game | test | 302 | 884 |
| Old Mormon Fort | `FreesideFortWorld` | Base game | child of Mojave Wasteland | 290 | 683 |
| Freeside | `FreesideWorld` | Base game | child of Mojave Wasteland | 258 | 2,028 |
| The High Road | `NVDLC04Road02World` | Lonesome Road | child of The Divide | 208 | 2,330 |
| Long 15 | `NVDLC04NukeNCR` | Lonesome Road | child of Mojave Wasteland | 182 | 1,212 |
| Freeside | `FreesideNorthWorld` | Base game | child of Mojave Wasteland | 173 | 2,153 |
| The Divide | `NVDLC04DivideWorld` | Lonesome Road | child of The Divide | 167 | 3,711 |
| The Lonesome Road | `NVDLC04Road01World` | Lonesome Road | child of The Divide | 154 | 3,145 |
| Courtyard | `GamorrahWorld` | Base game | child of Mojave Wasteland | 134 | 1,276 |
| Residential District | `NVDLC01VillaDean` | Dead Money | root | 128 | 1,959 |
| Medical District | `NVDLC01VillaChristine` | Dead Money | root | 119 | 1,294 |
| Dry Wells | `NVDLC04NukeLegion` | Lonesome Road | child of Mojave Wasteland | 117 | 805 |
| Boulder City Ruins | `BoulderCityWorld` | Base game | child of Mojave Wasteland | 112 | 1,434 |
| Salida del Sol North | `NVDLC01EastTownN` | Dead Money | root | 108 | 3,268 |
| Villa | `NVDLC01Villa` | Dead Money | root | 105 | 4,333 |
| Salida del Sol South | `NVDLC01EastTownS` | Dead Money | root | 103 | 2,171 |
| Holding pen for freeform encounters | `FFEncounterWorld` | Base game | holder | 87 | 190 |
| Puesta del Sol North | `NVDLC01WestTownN` | Dead Money | root | 69 | 2,857 |
| Puesta del Sol South | `NVDLC01WestTownS` | Dead Money | root | 61 | 2,275 |
| Higgs Village | `NVDLC03Higgs` | Old World Blues | child of Big MT | 46 | 750 |
| Courier's Mile | `NVDLC04NukeSilo2` | Lonesome Road | child of The Divide | 41 | 791 |
| Holder Space for Inverted Region | `FXInvertedDaylightWorld` | Base game | holder | 28 | 0 |
| Greenhouse | `GreenhouseWorld01` | Base game | child of Mojave Wasteland | 26 | 975 |
| Villa | `NVDLC01TestMap01` | Dead Money | test | 17 | 0 |
| Caesar's Tent | `TheFortWorld` | Base game | child of Mojave Wasteland | 14 | 258 |

This gives 27 playable candidates, 4 test or holder worlds, and 1 duplicate/LOD candidate [hypothesis]. The 27 include the Lonesome Road root and child worlds because their `WNAM` parent links are consistent and they carry placed references.

Cell totals:

- 44,592 cell records, 44,517 unique. The difference is 75 overrides.
- 516 interior cells and 44,076 exterior cells. `CELL` `DATA` bit 0 is the interior flag [documented: FOPDoc, CELL].
- 1,043 cells have an editor ID and 513 have a display name. Most exterior grid cells are intentionally unnamed.
- 42,474 `LAND` records cover 44,076 exterior cells. The difference is consistent with empty or LOD-only cells [hypothesis].
- 6,139 `NAVM` and 6 `NAVI` records cover navigation; 319 `REGN`, 98 `WTHR`, 46 `CLMT`, 92 `IMGS`, 112 `IMOD`, 40 `LGTM`, 29 `GRAS`, 3 `TREE`, 83 `WATR` and 34 `PWAT` cover world support.

World support counts:

| Record | Count | Role |
| --- | ---: | --- |
| `LAND` | 42,474 | Terrain |
| `NAVM` | 6,139 | Navmesh |
| `NAVI` | 6 | Navmesh info map |
| `REGN` | 319 | Region |
| `WTHR` | 98 | Weather |
| `CLMT` | 46 | Climate |
| `IMGS` | 92 | Image space |
| `IMOD` | 112 | Image-space modifier |
| `LGTM` | 40 | Lighting template |
| `GRAS` | 29 | Grass |
| `TREE` | 3 | Tree |
| `WATR` / `PWAT` | 83 / 34 | Water type and placed water |

## Items and equipment

| Area | Signatures | Raw | Unique | Notes |
| --- | --- | ---: | ---: | --- |
| Weapons | `WEAP` | 506 | 496 | Gun Runners' Arsenal adds 43 |
| Weapon mods | `IMOD` | 112 | 112 | Gun Runners' Arsenal adds 41 |
| Ammunition | `AMMO` | 145 | 145 | Gun Runners' Arsenal adds 27 |
| Ammunition effects | `AMEF` | 80 | 80 | Gun Runners' Arsenal adds 19 |
| Projectiles | `PROJ` | 156 | 155 | Gun Runners' Arsenal adds 23 |
| Explosions | `EXPL` | 225 | 223 | |
| Armor | `ARMO` | 489 | 489 | Pre-order packs add 4 |
| Armor addons | `ARMA` | 161 | 161 | |
| Ingestibles | `ALCH` | 251 | 226 | |
| Books | `BOOK` | 27 | 27 | |
| Ingredients | `INGR` | 1 | 1 | |
| Misc items | `MISC` | 604 | 603 | |
| Casino chips | `CHIP` | 6 | 6 | |
| Keys | `KEYM` | 313 | 313 | |
| Notes | `NOTE` | 1,225 | 1,225 | |
| Containers | `CONT` | 3,425 | 3,417 | |
| Enchantments | `ENCH` | 255 | 252 | |
| Spells | `SPEL` | 384 | 384 | |
| Magic effects | `MGEF` | 425 | 419 | |
| Form lists | `FLST` | 629 | 608 | |

`SLGM` (soul gem) has no records in this content set; Fallout: New Vegas does not use the Fallout 3 soul-gem path. `COBJ` is also absent; Fallout: New Vegas uses `RCPE` for crafting.

Caravan content is present but is not an item-only area: 324 `CCRD` cards, 13 `CDCK` decks, 6 `CMNY` money forms and 6 `CSNO` casino signs. It needs its own UI and rule scenarios even though its forms sit under the item census.

Gun Runners' Arsenal's item delta is the strongest public cross-check in this inventory. Its public description names new weapons, weapon mods, ammunition types, recipes, challenges and the Mad Bomber perk [documented: Bethesda Support]. The scan counts 43 weapons, 41 mods, 27 ammo types, 19 ammunition effects, 23 projectiles, 18 recipes and 21 challenges [observed].

## Actors and creatures

| Area | Signatures | Raw | Unique | Notes |
| --- | --- | ---: | ---: | --- |
| NPCs | `NPC_` | 4,222 | 4,220 | 3,775 named; the rest are templates or unnamed variants |
| Creatures | `CREA` | 2,238 | 2,235 | Leveled and template variants included |
| Races | `RACE` | 31 | 31 | |
| Actor references | `ACHR` | 3,957 | 3,942 | Placed NPCs |
| Creature references | `ACRE` | 3,804 | 3,739 | Placed creatures |
| Leveled characters | `LVLN` | 397 | 397 | |
| Leveled creatures | `LVLC` | 437 | 437 | |
| Factions | `FACT` | 772 | 772 | |
| Classes | `CLAS` | 101 | 100 | |
| Voice types | `VTYP` | 155 | 153 | |
| AI packages | `PACK` | 4,888 | 4,885 | 3,801 package conditions |
| Actor values | `AVIF` | 65 | 65 | |
| Body parts | `BPTD` | 58 | 58 | |
| Hair | `HAIR` | 67 | 67 | |
| Eyes | `EYES` | 12 | 12 | |
| Head parts | `HDPT` | 61 | 61 | |

The 7,761 actor and creature references are the placed instances; the 4,222 NPC and 2,238 creature records are the definitions they may point at. A parity scenario must compare both the base form and the placed reference, because level, inventory, AI package and enable state live on different layers.

## Perks, traits, challenges, recipes, leveled lists and encounters

| Area | Raw | Unique | Key sub-units |
| --- | ---: | ---: | --- |
| Perks | 259 | 257 | 254 named; 371 perk entries; 471 conditions |
| Traits | 16 | 16 | 10 base, 6 Old World Blues; all are `PERK` records with the trait flag |
| Challenges | 184 | 184 | Base 105; Dead Money 19; Honest Hearts 7; Old World Blues 21; Lonesome Road 11; Gun Runners' Arsenal 21 |
| Recipes | 291 | 291 | 651 ingredients; 336 outputs; 156 conditions |
| Leveled item lists | 3,481 | 3,479 | 16,959 entries |
| Leveled character lists | 397 | 397 | |
| Leveled creature lists | 437 | 437 | |
| All leveled lists | 4,315 | 4,315 | 21,178 entries |
| Encounter zones | 28 | 28 | 114 cell links, 2 worldspace links |

The trait count is a useful cross-check. The public trait list has 16 entries: 10 base-game traits and 6 added by Old World Blues [documented: Fallout Wiki, Traits]. The scan finds 16 trait-flagged `DATA` subrecords, split 10 base and 6 Old World Blues [observed]. The mapping of that bit to the GECK "Trait" checkbox is still a parser inference [hypothesis: H3].

The Gun Runners' Arsenal challenges are not generic achievements. Its 21 `CHAL` records sit alongside 21 new sounds and 18 recipes, so challenge progress, reward scripts and the associated crafting/economy loop must be tested together, not as separate counts.

## Audio, UI and assets

### Audio

| Unit | Count | Notes |
| --- | ---: | --- |
| Sound records | 3,676 | 3,540 carry sound data; 136 use a sound index |
| Music tracks | 29 | |
| Voice types | 155 | |
| OGG files | 63,575 | Includes voice, sound effects and ambient audio |
| WAV files | 4,638 | |
| MP3 files | 255 | 5 in archives, 250 loose music files |
| LIP files | 60,702 | Voice lip synchronisation |
| Audio and lip total | 129,170 | Files, not cues |

The sound and music records are the data-comparison layer. The file counts are the asset layer. Cue identity, order, looping, attenuation, priority and mix are audio-capture work. Voice and lip pairing is not proven by equal counts: 60,702 LIP files do not pair one-to-one with 63,575 OGG files because not every OGG is voice [hypothesis: H9].

### UI

| Unit | Count | Notes |
| --- | ---: | --- |
| Menu XML files | 121 | All in the base-game misc archive; no add-on menu XML was observed |
| Fonts | 9 | |
| Messages | 1,567 | Base 1,144; add-ons 423 |
| Load screens | 283 | Base 208; Dead Money 75; other add-ons 0 |
| Notes | 1,225 | Base 894; add-ons 331 |
| Menu icons | 12 | `MICN` |
| Cameras | 276 | `CAMS`; scene capture support, not a menu |
| Caravan menus | 9 | Part of the 121 XML files; the card game needs its own flow tests |

There are no SWF files in the scanned archives. The UI content is XML plus fonts, messages, notes and icons. The 121 XML files are base-game only; add-ons add records and assets but no menu XML in this install. That is an observed packaging fact, not a claim that add-ons add no UI behaviour: they reuse base menus and add messages, notes and load-screen records.

### Assets

| Extension | Count | Role |
| --- | ---: | --- |
| `nif` | 20,746 | Models |
| `dds` | 26,907 | Textures |
| `kf` | 5,014 | Animations |
| `spt` | 10 | SpeedTree |
| `lip` | 60,702 | Voice lip sync |
| `ogg` | 63,575 | Audio |
| `wav` | 4,638 | Audio |
| `mp3` | 255 | Music; 5 archived, 250 loose |
| `xml` | 121 | Menus |
| `egm` | 275 | FaceGen morphs |
| `egt` | 36 | FaceGen tint |
| `tri` | 49 | FaceGen triangles |
| `psa` | 14 | Animation |
| `fnt` | 9 | Fonts |
| `tex` | 9 | Font textures |
| `txt` | 34 | Credits and data text; 32 archived, 2 loose |
| `dat` | 6 | Data |
| `dlodsettings` | 25 | Distant LOD settings |
| `psd` | 2 | Source art |
| `ctl` | 1 | Control |
| `tai` | 1 | Texture animation |
| `bik` | 1 | Video |
| `sdp` | 16 | Shader cache/source |
| **Archive total** | **182,177** | Six base archives, one patch, fourteen add-on archives |
| Loose media/text | 269 | 250 music, 16 shader, 1 video, 2 text; cache and logs excluded |

The asset layer is indexed, not decoded. A data-comparison pass can prove that a path, size and hash match; it cannot prove that a NIF, DDS, KF, SPT or LIP decodes to the same geometry, pixels, animation or visemes. Those need the format decoders and image/audio capture.

## Coverage summary

| Method | Coverage now | What remains |
| --- | --- | --- |
| Data comparison | All plugins and archives indexed; record signatures, key subrecords, plugin hashes and archive-set hashes counted | Canonical dump, load-order winner map, archive precedence, decoded asset comparison, mutation and negative controls |
| Scripted playthrough | None | Every quest stage graph, dialogue condition/result, item use, perk effect, challenge, recipe, leveled-list draw, encounter and AI package |
| Image capture | None | Every menu, HUD state, worldspace/cell view, actor/creature appearance, item icon/model and terrain/weather bucket |
| Audio capture | None | Every sound and music cue, voice line, lip sync, loop, attenuation, priority and mix |
| Manual oracle | None | Long-tail branches, DLC questlines, endings, UI flows and any state that cannot yet be transplanted |

The L0 data pass is the only layer with actual counts. It is not a parity pass: no canonical dump was compared against a second independent reader for this ticket. The counts are the denominator for the later coverage claim.

## Hypotheses and unknowns

H1. `WastelandNVmini` is a LOD/duplicate world, not a playable worldspace. It has the same display name as the main Mojave world and a 64×64 grid. `[hypothesis]`

H2. The 27 worldspaces that are neither test, holder nor duplicate are playable candidates. `[hypothesis]`

H3. `PERK` `DATA` bit `0x1` is the GECK Trait flag. The resulting 16/10/6 split matches the public trait list. `[observed]` for the split; `[hypothesis]` for the bit.

H4. Courier's Stash contributes no unique data in this install; its content is the four pre-order packs. `[observed]` for this install; `[documented]` for the bundle definition; `[hypothesis]` for other installs.

H5. Unique form counts are valid for the declared load order. A different `Plugins.txt` can change which definition wins. `[hypothesis]`

H6. Archive file counts are union counts. A path that exists in the base archive and a patch or add-on archive is counted twice; the winner is unresolved. `[hypothesis]`

H7. `INFO` response counts are `TRDT` subrecords. A response is a definition, not a runtime line; shared, conditional and fallback responses are not separated. `[hypothesis]`

H8. `SCPT` `SCDA` is compiled script data and `SCTX` is source. The byte total is exact, but no VM executed it and no block order was observed. `[observed]` for bytes; `[hypothesis]` for behaviour.

H9. Voice/lip pairing is not one-to-one. Some OGG files are sound effects, ambience or music, and some voice lines may use non-lip audio. `[hypothesis]`

H10. One content set was scanned and its locale identity is unrecorded. Localised plugins, string tables, fonts and voice sets may change hashes and counts. `[hypothesis]`

H11. The 121 menu XML files are the complete menu XML set for this install. Add-ons may add menus in another packaging or locale. `[hypothesis]`

H12. Gun Runners' Arsenal's 21 challenges, 18 recipes and 1 perk are the intended cross-check against its public description. The counts match; the runtime behaviour is not tested. `[observed]`

H13. The 1,919,116 script bytes are shipped `SCDA` data in `SCPT` records. Inline script data also exists on `INFO` (8,651 `SCDA`), `QUST` (1,058) and `PERK` (7), but its bytes are not included in that total and the inline set is not fully enumerated. `[hypothesis]`

H14. Interior and exterior cell counts follow `CELL` group context. `DATA` bit 0 is the documented interior flag but was not used as a cross-check. A cell whose group context and flag disagree would change the split. `[hypothesis]`

## Open decisions

1. Which retail build, storefront, patch level and locale is the canonical oracle? The hashes on this page identify one install, not a canonical one.
2. Which load order is canonical for unique counts and oracle runs? The release order used here may not match a machine's `Plugins.txt` or the Ultimate Edition packaging.
3. Does any official packaging ship a separate Courier's Stash plugin or archive? If yes, re-scan it; if no, the four pack rows are the complete content.
4. Which worldspaces and cells are playable? Settle the test, holder, duplicate/LOD and child-world classification before quoting a playable cell count.
5. What is the script unit? `SCPT` form, inline script header, script-bearing record, or all three? The current census counts the first and only partly the second and third.
6. What is the dialogue unit? Topic, info, response or voice line? The current census counts all four separately.
7. Are leveled-list draws exact or statistical? This depends on the RNG seed decision in [acceptance.md](acceptance.md#open-decisions) item 8.
8. Is audio acceptance cue-and-envelope only, or sample-level for a subset? Which device and mix are canonical?
9. Is UI coverage menu-by-menu, or a smaller flow matrix? Which fonts, scaling and localisation variants are in scope?
10. Is asset coverage listing-level or decoded-level? Define the decode set for NIF, DDS, KF, SPT, LIP, XML and audio.
11. Does "all official add-ons" include every storefront and Ultimate Edition packaging, or only the six named add-ons plus the four packs?
12. What are the release coverage thresholds per layer and per add-on? The counts here are a denominator, not a target.

## Sources

Public documentation:

- [Fallout Wiki: Fallout: New Vegas DLC](https://fallout.wiki/wiki/Fallout:_New_Vegas_DLC) — add-on list, release order, Courier's Stash definition.
- [Fallout Wiki: Courier's Stash](https://fallout.wiki/wiki/Courier%27s_Stash) — the four-pack compilation and item list.
- [Bethesda Support: How do I access each DLC in Fallout: New Vegas?](https://help.bethesda.net/app/answers/detail/a_id/66253/~/how-do-i-access-each-dlc-in-fallout%3A-new-vegas%3F) — story add-on access and Gun Runners' Arsenal contents.
- [Fallout Wiki: Fallout: New Vegas Traits](https://fallout.wiki/wiki/Fallout:_New_Vegas_Traits) — 16 traits, 10 base and 6 Old World Blues.
- [GECK: Form Type IDs](https://geckwiki.com/index.php/Form_Type_IDs) — signature-to-form mapping.
- [GECK: Perk](https://geckwiki.com/index.php/Category:Perk) — Trait checkbox and perk entries.
- [GECK: Challenge](https://geckwiki.com/index.php/Challenge) — challenge types and fields.
- [GECK: Recipe Entry](https://geckwiki.com/index.php/Recipe_Entry) — recipe categories, ingredients and outputs.
- [GECK: Leveled Lists](https://geckwiki.com/index.php/Category:Leveled_Lists) — leveled item, character and creature lists.
- [GECK: Encounter Zone](https://geckwiki.com/index.php/Encounter_Zone) — zone level, reset and ownership.
- [GECK: Dialogue](https://geckwiki.com/index.php/Dialogue) — topics and infos.
- [GECK: Quest](https://geckwiki.com/index.php/Quest) — stages, objectives and conditions.
- [GECK: Script](https://geckwiki.com/index.php/Script) — script records and blocks.
- [GECK: Sound](https://geckwiki.com/index.php/Sound) — sound records.
- [GECK: Menu](https://geckwiki.com/index.php/Menu) — menu XML.
- [FOPDoc: Fallout: New Vegas records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html) — record index.
- [FOPDoc: WRLD](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html), [CELL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html), [REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [QUST](https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html), [INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html), [SCPT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SCPT.html), [PERK](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html), [CHAL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CHAL.html), [RCPE](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RCPE.html), [ECZN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html) — field and subrecord definitions.

Internal documents:

- [Acceptance](acceptance.md) — oracle classes, scenario layers, comparison types and tolerances.
- [ESM container](../formats/esm-container.md) — plugin, group, record, subrecord and FormID rules.
- [Cell records](../formats/cell-records.md) — cell tree, `WRLD`/`CELL`/`LAND`/`REFR` details and base-game reference context.
- [BSA paths](../formats/bsa-paths.md) — archive lookup and precedence vocabulary.

No decompilation source, identifier, comment, structure or asset was used for this page.

## Appendix: full record signature census

`Raw` counts every record in every plugin. `Unique` keeps the last definition per `(origin plugin, FormID)` in the declared load order. Signature names are public format vocabulary.

| Signature | Raw | Unique |
| --- | ---: | ---: |
| `ACHR` | 3,957 | 3,942 |
| `ACRE` | 3,804 | 3,739 |
| `ACTI` | 1,840 | 1,837 |
| `ADDN` | 38 | 38 |
| `ALCH` | 251 | 226 |
| `ALOC` | 101 | 93 |
| `AMEF` | 80 | 80 |
| `AMMO` | 145 | 145 |
| `ANIO` | 161 | 161 |
| `ARMA` | 161 | 161 |
| `ARMO` | 489 | 489 |
| `ASPC` | 145 | 145 |
| `AVIF` | 65 | 65 |
| `BOOK` | 27 | 27 |
| `BPTD` | 58 | 58 |
| `CAMS` | 276 | 276 |
| `CCRD` | 324 | 324 |
| `CDCK` | 13 | 13 |
| `CELL` | 44,592 | 44,517 |
| `CHAL` | 184 | 184 |
| `CHIP` | 6 | 6 |
| `CLAS` | 101 | 100 |
| `CLMT` | 46 | 46 |
| `CMNY` | 6 | 6 |
| `CONT` | 3,425 | 3,417 |
| `CPTH` | 418 | 418 |
| `CREA` | 2,238 | 2,235 |
| `CSNO` | 6 | 6 |
| `CSTY` | 132 | 132 |
| `DEBR` | 6 | 6 |
| `DEHY` | 5 | 5 |
| `DIAL` | 21,560 | 21,298 |
| `DOBJ` | 1 | 1 |
| `DOOR` | 478 | 474 |
| `ECZN` | 28 | 28 |
| `EFSH` | 44 | 44 |
| `ENCH` | 255 | 252 |
| `EXPL` | 225 | 223 |
| `EYES` | 12 | 12 |
| `FACT` | 772 | 772 |
| `FLST` | 629 | 608 |
| `FURN` | 256 | 256 |
| `GLOB` | 255 | 255 |
| `GMST` | 650 | 649 |
| `GRAS` | 29 | 29 |
| `HAIR` | 67 | 67 |
| `HDPT` | 61 | 61 |
| `HUNG` | 5 | 5 |
| `IDLE` | 1,745 | 1,742 |
| `IDLM` | 220 | 220 |
| `IMAD` | 299 | 299 |
| `IMGS` | 92 | 92 |
| `IMOD` | 112 | 112 |
| `INFO` | 28,933 | 28,896 |
| `INGR` | 1 | 1 |
| `IPCT` | 147 | 147 |
| `IPDS` | 73 | 73 |
| `KEYM` | 313 | 313 |
| `LAND` | 42,474 | 42,467 |
| `LGTM` | 40 | 40 |
| `LIGH` | 731 | 731 |
| `LSCR` | 283 | 283 |
| `LSCT` | 1 | 1 |
| `LTEX` | 100 | 100 |
| `LVLC` | 437 | 437 |
| `LVLI` | 3,481 | 3,479 |
| `LVLN` | 397 | 397 |
| `MESG` | 1,567 | 1,567 |
| `MGEF` | 425 | 419 |
| `MICN` | 12 | 12 |
| `MISC` | 604 | 603 |
| `MSET` | 144 | 144 |
| `MSTT` | 304 | 304 |
| `MUSC` | 29 | 29 |
| `NAVI` | 6 | 6 |
| `NAVM` | 6,139 | 6,129 |
| `NOTE` | 1,225 | 1,225 |
| `NPC_` | 4,222 | 4,220 |
| `PACK` | 4,888 | 4,885 |
| `PERK` | 259 | 257 |
| `PGRE` | 297 | 297 |
| `PROJ` | 156 | 155 |
| `PWAT` | 34 | 34 |
| `QUST` | 642 | 640 |
| `RACE` | 31 | 31 |
| `RADS` | 5 | 5 |
| `RCCT` | 11 | 11 |
| `RCPE` | 291 | 291 |
| `REFR` | 420,066 | 419,409 |
| `REGN` | 319 | 317 |
| `REPU` | 13 | 13 |
| `RGDL` | 44 | 44 |
| `SCOL` | 128 | 128 |
| `SCPT` | 3,715 | 3,707 |
| `SLPD` | 5 | 5 |
| `SOUN` | 3,676 | 3,646 |
| `SPEL` | 384 | 384 |
| `STAT` | 9,688 | 9,667 |
| `TACT` | 132 | 132 |
| `TERM` | 515 | 515 |
| `TREE` | 3 | 3 |
| `TXST` | 620 | 620 |
| `VTYP` | 155 | 153 |
| `WATR` | 83 | 83 |
| `WEAP` | 506 | 496 |
| `WRLD` | 41 | 33 |
| `WTHR` | 98 | 98 |

The census contains 107 distinct record signatures. The pass reported no truncated group or record. That is a parser observation, not an independent validation; a second reader is still required for L0 acceptance.
