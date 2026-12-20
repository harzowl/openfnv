# Plugin loading

`openfnv-loader` connects the plugin container, typed records and the runtime world. It is exposed as `openfnv::loader`.

## Passes

A load has three passes over the plugin's records:

1. Add a form header for every record. Unsupported record types get `RecordKind::Other`; they still exist for references and saves.
2. Decode the supported components: model-bearing object records (`STAT`, `MSTT`, `DOOR`, `ACTI`, `TACT`, `TERM`, `PWAT`, `TREE` and `FURN`), static collections, worldspaces, weather, climates, regions, globals, game settings, image-space records, cells, landscapes, landscape textures and texture sets, scripts (`SCPT`), quests (`QUST`), actor bases (`NPC_`, `CREA`), factions (`FACT`), races (`RACE`), classes (`CLAS`), perks (`PERK`) and voice types (`VTYP`). Cells find their worldspace through the enclosing world-children group; landscapes attach to the cell in their cell-children group.
3. Decode and place `REFR`, `ACHR` and `ACRE` records. A reference finds its cell through the enclosing cell-children group, resolves its base form and enable-state parent and checks that the base exists.

The passes make file order irrelevant for references that point at forms later in the file, matching the data handler's separation of form loading from reference construction.

## Scripts and quests

The loader decodes `SCPT` records through `Script::decode` and resolves every direct `SCRO` form reference through the load order; quest links and scriptable base-form `SCRI` links (items, statics/doors/activators and `NPC_`/`CREA` actor bases) are resolved the same way. Actor bases also resolve race, class, voice, death-item, template and faction links; factions resolve relation targets, and races resolve their default voices. The decoded components are stored on their world forms, and the script runtime screens quest scripts before scheduling them.

## Group context

The container keeps each record's enclosing group. The loader walks the parent chain:

- The nearest world-children group label is the cell's worldspace.
- The nearest cell-children, persistent, temporary or visible-distant group label is the reference's cell.

Labels are file-local FormIDs and are resolved through the same load order as record IDs.

## Enable state

Placed references (`REFR`, `ACHR` and `ACRE`) decode `XESP` into an enable-state parent, copy the record header's `0x800` flag into the reference's initially-disabled state, decode `XLKR` linked references, `ONAM` open-by-default flags and `XLOC` lock data, and resolve the parent and linked-reference FormIDs through the load order like the base form. Overrides replace those fields with each reference record. `WATR` records keep a `RecordKind::Water` header without a component decoder so water remap commands can validate loaded forms.

## Spawn

The loader no longer chooses a spawn point. It resolves each placed reference's `XTEL` door FormID through the load order and stores the reference in its cell; `World::entry_spawn` performs the engine's centre-on-cell search over the cell's references and the persistent references positioned in its exterior grid square when the session needs an entry pose.

## Landscape textures

`LTEX` and `TXST` decode in the component pass. Landscape base and alpha layer FormIDs are resolved through the load order as the terrain is attached, and the `LTEX` texture set link is resolved the same way. The renderer can then follow a quadrant's base texture to its diffuse path; archive lookup is currently performed by the retail frame test.

## Landscapes

A `LAND` record is a form header with no place in the reference list, so the loader stores its decoded terrain on the owning cell. A later `LAND` replaces the earlier one for that cell. The base plugin contains one `LAND` whose deflate stream is corrupt; the reader rejects it, and the loader skips and counts it in `skipped_landscapes`, matching the engine's warning-and-continue path. Every other landscape attaches to its cell.

## Overrides

A later `CELL` record with the same FormID replaces the cell definition and worldspace but keeps its ordered references. A later placed reference record replaces the reference in place, moving it between cells when needed. Statics and worldspaces overwrite their components. The world upserts cells and references, so a base game plus add-on set loads without duplicate errors.

## Invalid references

The retail plugins contain references with no `NAME` or `DATA`, and references whose base FormID has no record. The original engine warns and keeps an invalid reference; the loader skips it and counts it in `skipped_references`. A skipped reference is not placed in a cell and will not render.

## Discovery and load order

`installed_plugin_paths` scans the game data directory for `.esm` and `.esp` files. `FalloutNV.esm` is always enabled; another plugin is enabled when a sibling `.NAM` marker exists. Master files sort before plugins, equal groups sort by ascending last-write time, and declared masters are moved before their dependents. This produces the canonical official add-on order used for FormID resolution and archive mounting.

## Scope

`load_set` walks plugins that are already open in load order and applies overrides eagerly. Startup uses `Loader::load_library_deferred` with a `PluginLibrary`: it reads each `TES4` header to validate masters and load order, opens one plugin body at a time to index forms, shared components and cell metadata, then records each cell's `LAND` and placed-reference payload as a compact record range before dropping the body.

`DeferredCells::ensure_window` opens only the plugin files and record ranges needed for cells entering the requested window, including gridless or persistent-child cells in the same worldspace. References that override another record keep only the latest resolved FormID, and base/cell availability checks use the first plugin that introduced the form, matching the eager passes. Active script form references are preloaded before the first session so script-driven enables and moves still resolve outside the player's window.

The app opens add-on archives through `AssetSource::open_with_plugins` in the same load order. `Loader::load_library` remains the eager variant for callers that need every record immediately.

Plugin parsers also reject counts and allocations that exceed remaining input bytes or documented limits. ESM group depth is capped at 32 and compressed record output at 64 MiB; the NIF, DDS and BSA limits and malformed-item tests are documented in their format pages under `docs/formats/`.

## Tests

Discovery tests cover marker filtering, empty-file skipping, master ordering and the missing base plugin. Load-order tests cover `PluginLibrary` opening bodies on demand. Group lookup has unit tests, and the world stores and retrieves a cell landscape. Component tests decode actor bases, factions, races, classes, perks and voice types and check their resolved links. The env-gated retail tests check the installed official plugin order, load `FalloutNV.esm` and check that statics, cells and references exist, that a static has a model, that Goodsprings has its landscape with the expected corner height and four base layers, that the corrupt landscape is counted, and that a sampled reference has a live base and cell. An add-on test loads `HonestHearts.esm` with the base plugin and checks that its rain script, quest and activator references are decoded and linked.
