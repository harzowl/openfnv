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
