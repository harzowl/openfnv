# Plugin loading

`openfnv-loader` connects the plugin container, typed records and the runtime world. It is exposed as `openfnv::loader`.

## Passes

A load has three passes over the plugin's records:

1. Add a form header for every record. Unsupported record types get `RecordKind::Other`; they still exist for references and saves.
2. Decode the supported components: `STAT`, `WRLD` and `CELL`. Cells find their worldspace through the enclosing world-children group.
3. Decode and place `REFR` records. A reference finds its cell through the enclosing cell-children group, resolves its base form and checks that both exist.

The passes make file order irrelevant for references that point at forms later in the file, matching the data handler's separation of form loading from reference construction.

## Group context

The container keeps each record's enclosing group. The loader walks the parent chain:

- The nearest world-children group label is the cell's worldspace.
- The nearest cell-children, persistent, temporary or visible-distant group label is the reference's cell.

Labels are file-local FormIDs and are resolved through the same load order as record IDs.

## Missing bases

The retail base plugin contains at least one reference whose base FormID has no record. The original engine warns and keeps an invalid reference; the loader skips it and counts it in `skipped_references`. A skipped reference is not placed in a cell and will not render.

## Scope

This slice loads one plugin at a time in load order. Cross-plugin override replacement, cell-reference merging and the DLC discovery path are later slices. `load_set` walks the plugins but does not yet implement override replacement.

## Tests

Group lookup has unit tests. The env-gated retail test loads `FalloutNV.esm` and checks that statics, cells and references exist, that a static has a model, and that a sampled reference has a live base and cell.
