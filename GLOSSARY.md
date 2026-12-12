# Glossary

- **Plugin** — an ESM or ESP file that holds records. `FalloutNV.esm` is the base-game master.
- **Master** — a plugin listed by another plugin and loaded before it.
- **FormID** — a 32-bit identifier. The high byte is the plugin index, the low 24 bits are the object ID.
- **Record** — a typed item in a plugin, such as `CELL` or `STAT`.
- **Subrecord** — a typed field inside a record, such as `DATA` or `MODL`.
- **Group** — a container of records or other groups inside a plugin.
- **Worldspace** — a named exterior world, such as the Mojave.
- **Cell** — a unit of the world. Exterior cells are on a grid.
- **Reference** — a placed instance of a base record in a cell.
- **Base record** — the shared definition a reference points at, such as a static mesh.
- **Landscape** — the terrain record and its height, normal, colour, and texture data.
- **Render chunk** — a spatial bucket of drawable instances used for culling, LOD and residency.
- **Render instance** — one drawable thing in the render world, with one or more representations.
- **Representation** — one drawable form of a render instance at a given detail level, such as full detail, a LOD level, or an imposter.
- **Residency** — the bounded set of render assets kept loaded.
- **Density pyramid** — a chain of height fields where each level halves the sample density.
- **Transition strip** — the boundary mesh that joins a finer and a coarser terrain level.
- **Screen-space error** — the projected size of a geometric error, used to choose a LOD level.
