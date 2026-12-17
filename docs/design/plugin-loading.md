# Plugin loading

`openfnv-loader` connects the plugin container, typed records and the runtime world. It is exposed as `openfnv::loader`.

## Passes

A load has three passes over the plugin's records:

1. Add a form header for every record. Unsupported record types get `RecordKind::Other`; they still exist for references and saves.
2. Decode the supported components: statics, doors and activators (`STAT`, `MSTT`, `DOOR`, `ACTI`), static collections, worldspaces, weather, climates, regions, globals, game settings, image-space records, cells, landscapes, landscape textures and texture sets, scripts (`SCPT`) and quests (`QUST`). Cells find their worldspace through the enclosing world-children group; landscapes attach to the cell in their cell-children group.
3. Decode and place `REFR` records. A reference finds its cell through the enclosing cell-children group, resolves its base form and enable-state parent and checks that the base exists.

The passes make file order irrelevant for references that point at forms later in the file, matching the data handler's separation of form loading from reference construction.

## Scripts and quests

The loader decodes `SCPT` records through `Script::decode` and resolves every direct `SCRO` form reference through the load order; a later `QUST` script link in `SCRI` is resolved the same way. The decoded script and quest components are stored on their world forms and the script runtime screens quest scripts before scheduling them.

## Group context

The container keeps each record's enclosing group. The loader walks the parent chain:

- The nearest world-children group label is the cell's worldspace.
- The nearest cell-children, persistent, temporary or visible-distant group label is the reference's cell.

Labels are file-local FormIDs and are resolved through the same load order as record IDs.

## Enable state

`REFR` decodes `XESP` into an enable-state parent and copies the record header's `0x800` flag into the reference's initially-disabled state. The loader resolves the parent FormID through the load order like the base form. Overrides replace those fields with each reference record.

## Spawn

The loader no longer chooses a spawn point. It resolves each `REFR`'s `XTEL` door FormID through the load order and stores the reference in its cell; `World::entry_spawn` performs the engine's centre-on-cell search over the cell's references when the session needs an entry pose.

## Landscape textures

`LTEX` and `TXST` decode in the component pass. Landscape base and alpha layer FormIDs are resolved through the load order as the terrain is attached, and the `LTEX` texture set link is resolved the same way. The renderer can then follow a quadrant's base texture to its diffuse path; archive lookup is currently performed by the retail frame test.

## Landscapes

A `LAND` record is a form header with no place in the reference list, so the loader stores its decoded terrain on the owning cell. A later `LAND` replaces the earlier one for that cell. The base plugin contains one `LAND` whose deflate stream is corrupt; the reader rejects it, and the loader skips and counts it in `skipped_landscapes`, matching the engine's warning-and-continue path. Every other landscape attaches to its cell.

## Overrides

A later `CELL` record with the same FormID replaces the cell definition and worldspace but keeps its ordered references. A later `REFR` record replaces the reference in place, moving it between cells when needed. Statics and worldspaces overwrite their components. The world upserts cells and references, so a base game plus add-on set loads without duplicate errors.

## Invalid references

The retail plugins contain references with no `NAME` or `DATA`, and references whose base FormID has no record. The original engine warns and keeps an invalid reference; the loader skips it and counts it in `skipped_references`. A skipped reference is not placed in a cell and will not render.

## Discovery and load order

`installed_plugin_paths` scans the game data directory for `.esm` and `.esp` files. `FalloutNV.esm` is always enabled; another plugin is enabled when a sibling `.NAM` marker exists. Master files sort before plugins, equal groups sort by ascending last-write time, and declared masters are moved before their dependents. This produces the canonical official add-on order used for FormID resolution and archive mounting.

## Scope

`load_set` walks plugins that are already open in load order and applies overrides. Startup instead uses `PluginLibrary`: it reads only each `TES4` header to validate masters and load order, then `Loader::load_library` opens one plugin body at a time in load order and drops it before opening the next. This keeps discovery eager and deterministic while bounding startup memory by the largest plugin body. The app opens add-on archives through `AssetSource::open_with_plugins` in that same load order.

Plugin parsers also reject counts and allocations that exceed remaining input bytes or documented limits. ESM group depth is capped at 32 and compressed record output at 64 MiB; the NIF, DDS and BSA limits and malformed-item tests are documented in their format pages under `docs/formats/`.

## Tests

Discovery tests cover marker filtering, empty-file skipping, master ordering and the missing base plugin. Load-order tests cover `PluginLibrary` opening bodies on demand. Group lookup has unit tests, and the world stores and retrieves a cell landscape. The env-gated retail tests check the installed official plugin order, load `FalloutNV.esm` and check that statics, cells and references exist, that a static has a model, that Goodsprings has its landscape with the expected corner height and four base layers, that the corrupt landscape is counted, and that a sampled reference has a live base and cell. An add-on test loads `HonestHearts.esm` with the base plugin and checks that its rain script, quest and activator references are decoded and linked.
