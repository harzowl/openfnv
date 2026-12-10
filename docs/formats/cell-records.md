# Cell records

## Overview

A cell is a group-tree entry, not a standalone record. Loading one exterior cell means walking the plugin header, the worldspace group path, the `CELL` record, its landscape, and the references under it. Rendering the terrain needs `LTEX` and `TXST`. Rendering placed static geometry needs the base records that carry a model: `STAT`, and for this slice also `MSTT` and `SCOL`.

Required record types for the slice:

- `TES4`, `GRUP`, `WRLD`, `CELL`, `LAND`, `REFR`
- `STAT`, `MSTT`, `SCOL`
- `LTEX`, `TXST`, `WATR`

Ignore for the first slice: `NAVM`/`NAVI`, `TREE`, `GRAS`, `REGN`, `LIGH`, interactive props (`DOOR`, `ACTI`, `CONT`, `FURN`, `MISC`, `TERM`, `TACT`, `BOOK`), actors, items, scripts, quests, dialogue, audio, and tree LOD. Also ignore the gameplay-only subrecords on the records listed above.

The absolute minimum is `STAT` only. `MSTT` and `SCOL` are recommended in the same pass because they reuse the `STAT` model path; together `STAT`, `MSTT` and `SCOL` account for about 81% of placed references in the base game's main exterior worldspace. `TREE` is another 12% but uses SpeedTree, which is outside this slice. A cell rendered without `MSTT`, `SCOL` and the interactive props has holes, but the terrain and most static geometry still render.

This report stops at plugin data. Resolving model and texture paths through archives, and reading the model files themselves, belongs to the archive and mesh format tickets.

## Group path

An exterior cell is reached through this shape:

```
TES4
GRUP type 0  "WRLD"
  WRLD
  GRUP type 1  world children, label = WRLD FormID
    GRUP type 4  exterior cell block, label = block coordinates
      GRUP type 5  exterior cell sub-block, label = sub-block coordinates
        CELL
        GRUP type 6  cell children, label = CELL FormID
          GRUP type 8  persistent children
          GRUP type 9  temporary children
            REFR, LAND, NAVM, ...
```

The group header is 24 bytes and the record header is 24 bytes. A group label is a four-byte record signature for type 0, a FormID for types 1, 6, 7, 8, 9 and 10, and packed coordinates for types 2 to 5. For exterior lookup, block key is `cellX >> 5`, `cellY >> 5`; sub-block key is `cellX >> 3`, `cellY >> 3`. A parser can also walk the groups and match `XCLC` instead of computing keys, which is simpler and still fast enough for one cell.

`LAND` is a cell child, but do not assume it is directly under group 6. The original engine accepts cell-child records in groups 6, 8 and 9, so scan all three for `LAND` and `REFR`. Group 10 (visible distant children) and the `TLOD` record are object-LOD inputs; see [distant terrain LOD](lod.md).

## Required data

| Record | Keep | Drop for the slice | Notes |
| --- | --- | --- | --- |
| `TES4` | `HEDR`, `MAST`, `DATA` | `CNAM`, `SNAM`, `ONAM`, `OFST`, `DELE`, `SCRN` | Needed for the file version, master list and FormID ownership. A single base-game master works with direct IDs, but the parser should still build the master list. `ONAM` lists overridden records and is only needed for multi-plugin loading. |
| `GRUP` | 24-byte header, group types 0, 1, 4, 5, 6, 8, 9 | types 2, 3, 7, 10 | Type 0 top level, 1 world children, 4 exterior block, 5 exterior sub-block, 6 cell children, 8 persistent children, 9 temporary children. Types 2 and 3 are interior cells; 7 is dialogue; 10 is distant LOD. |
| `WRLD` | `EDID`, `DATA`, `DNAM`, `CNAM` | `FULL`, `ICON`, `MICO`, `MNAM`, `ONAM`, `INAM`, `ZNAM`, `NNAM`, `XNAM`, `WNAM`, `PNAM`, `NAM2`, `NAM3`, `NAM4`, `IMPF`, `IMPS`, `OFST` | `EDID` selects the worldspace. `DATA` carries flags such as small world and no LOD water. `DNAM` stores the default land and water heights. `CNAM` is the climate; see [weather records](weather-records.md). `NAM2` is the water type, `NAM3`/`NAM4` the LOD water type and height. `WNAM`/`PNAM` chain a parent worldspace; the parent-use water flag inherits its water type. The cell does not live inside the `WRLD` record; it lives in the child groups. |
| `CELL` | `DATA`, `XCLC` | `EDID`, `FULL`, `XCLL`, `LTMP`, `LNAM`, `XCLW`, `XNAM`, `XCLR`, `XCIM`, `XCET`, `XEZN`, `XCCM`, `XCWT`, `XOWN`, `XRNK`, `XCAS`, `XCMT`, `XCMO`, `IMPF`, `IMPS` | `DATA` bit 0 says interior. Bit 1 marks a cell with water; bit 3 disables LOD water. `XCLC` gives grid X and Y. Its low flag bits hide individual land quadrants; keep them if the cell has holes. `XCLW` is the cell water height and `XCWT` the water type. `f32::MAX` and `i32::MIN` are “use the worldspace default” sentinels, not heights. `XCLL`, `LTMP` and `LNAM` are lighting, deferred. |
| `LAND` | `DATA`, `VHGT`, `VNML`, `BTXT` | `MPCD`, `VCLR`, `ATXT`, `VTXT` | `DATA` is a 32-bit presence field. Bit 0 gates height and normals, bit 1 gates vertex colors. `VHGT` is the 33x33 height map, `VNML` the 33x33 normals, `BTXT` one base landscape texture per quadrant. `VCLR` is optional color; `ATXT`/`VTXT` are alpha layers and can wait. |
| `LTEX` | `TNAM` | `EDID`, `ICON`, `MICO`, `HNAM`, `SNAM`, `GNAM` | `TNAM` points at the `TXST` texture set. Icons, Havok material, specular exponent and grass are not needed to draw terrain. |
| `TXST` | `TX00`, `TX01` | `EDID`, `OBND`, `TX02`, `TX03`, `TX04`, `TX05`, `DODT`, `DNAM` | `TX00` is the base image, `TX01` the normal/specular map. The other slots are optional material features. |
| `WATR` | `ANAM`, `FNAM`, `DATA`, `DNAM` | `EDID`, `FULL`, `NNAM`, `MNAM`, `SNAM`, `XNAM`, `GNAM` | `ANAM` is opacity, `FNAM` the water flags, `DATA` the damage per second, and `DNAM` the visual data: sun power, reflectivity, fresnel, above-water fog, shallow/deep/reflection colours and the noise parameters. Missing textures resolve to the documented fallback material. |
| `PWAT` | `OBND`, `MODL`, `DNAM` | `EDID` | A placeable water quad. `OBND` is the quad box; `MODL` names the water mesh; `DNAM` holds render flags and a `WATR` FormID. A placed `PWAT` reference draws one horizontal quad at its position, sized from `OBND` times `XSCL` and rotated by `DATA`. This is the visible water in interiors and in exterior pools; the cell `XCLW` value is a height query, not a rendered interior plane. |
| `REFR` | `NAME`, `DATA`, `XSCL`, `XESP` | `EDID`, `RCLR`, `XEZN`, `XRGD`, `XRGB`, `XPRM`, `XTRI`, `XMBP`, `XMBO`, `XTEL`, `XMRK`, `FNAM`, `FULL`, `TNAM`, `WMI1`, `MMRK`, `CNAM`, `BNAM`, `MNAM`, `NNAM`, `XSRF`, `XSRD`, `XTRG`, `XLCM`, `XPRD`, `XPPA`, `INAM`, `SCHR`, `SCDA`, `SCTX`, `SCRO`, `XOWN`, `XRNK`, `XLOC`, `XCNT`, `XRDS`, `XHLP`, `XRAD`, `XCHG`, `XAMT`, `XAMC`, `XPWR`, `XLTW`, `XDCR`, `XLKR`, `XCLP`, `XAPD`, `XAPR`, `XATO`, `XEMI`, `XMBR`, `XACT`, `ONAM`, `XIBS`, `XNDP`, `XPOD`, `XPTL`, `XSED`, `XRMR`, `XLRM`, `XOCP`, `XORD`, `XLOD` | `NAME` is the base object, `DATA` is 24 bytes of position and rotation. `XSCL` is scale and is present on most references, so it is not optional in practice. `XESP` is the enable parent; read it when present so disabled objects do not appear. Everything else is interaction, ownership, audio, map marker, navmesh or LOD data. |
| `STAT` | `MODL` | `EDID`, `OBND`, `MODT`, `MODS`, `MODD`, `BRUS`, `RNAM` | `MODL` is the model path. `MODT`/`MODS` are texture swaps; skip them first and use the model's own materials. `OBND` is object bounds, sounds are not needed. |
| `MSTT` | model data (`MODL`, optional `MODT`/`MODS`), `DATA` | `EDID`, `OBND`, `FULL`, destruction data, `SNAM` | Same visible model as `STAT`, with a byte of behaviour data and a sound. Treat it as a static mesh for this slice. |
| `SCOL` | `ONAM`, `DATA` | `EDID`, `OBND`, `MODL` | A static collection is a list of `STAT` placements. Each `ONAM` names the part and the following `DATA` holds one or more 28-byte placements: position, Euler rotation, scale. Compose every placement in the reference's local space. Missing the repeated placements leaves the far end of a room or power-line segment unbuilt. If schedule pressure forces a cut, cut `SCOL` before `MSTT`. |

## Per-subrecord detail

`CELL` / `XCLC` is normally 12 bytes: grid X (int32), grid Y (int32), flags (uint32). Some shipped cells store only the two grid words; treat the missing flags as zero. The low four flag bits force-hide land quadrants 1 to 4. Cell grid units are 4096 world units.

`LAND` is a 33x33 field split into four 17x17 quadrants:

- `VHGT`: one float base, then 33 rows of 33 signed bytes, then three unused bytes. Heights are signed-byte deltas: the first column accumulates vertically from the previous row's first value, then each row accumulates horizontally from its own first value. The resulting value is scaled by 8 to get world units.
- `VNML`: 1089 triples of signed bytes, normalised to -1..1. If absent, compute normals from `VHGT`.
- `VCLR`: 1089 triples of RGB bytes, normalised to 0..1.
- `BTXT` / `ATXT`: 8-byte headers of `LTEX` FormID, quadrant byte, one unused byte, layer int16. `BTXT` is the base layer, `ATXT` an alpha layer.
- `VTXT`: an array of 8-byte entries: position uint16, two unused bytes, opacity float32. The engine divides opacity by 100 when it is above 1.0. Skip until alpha layers are in scope.

`REFR` / `DATA` is 24 bytes: three floats of position and three floats of rotation, in radians. The original composes the rotation in X * Y * Z order with clockwise axis matrices. Apply that before the shared Z-up to Y-up axis seam. `XSCL` is one float. `XESP` is a FormID, a flags byte and three unused bytes.

`LTEX` / `TNAM` is a FormID of the texture set. `TXST` / `TX00` to `TX05` are strings. `STAT` / `MODL` is a string.

`PWAT` / `OBND` is six little-endian int16 values: minimum X, Y, Z then maximum X, Y, Z. `DNAM` is eight bytes: a `uint32` render-flag mask followed by the `WATR` FormID. The `OBND` Z range is normally zero because the quad is horizontal; use `OBND` X and Y extent times the reference scale, not the mesh's own geometry bounds. The box can be off-centre, so place the quad centre at the reference position plus the scaled, rotated `OBND` centre; `BathtubWater` is the shipped example.

## What is ignored and why

| Category | Records | Why it can wait |
| --- | --- | --- |
| Vegetation | `TREE`, `GRAS` | Trees are SpeedTree assets in this game, not meshes from the static model path. Grass is instanced decoration. Both need extra render and placement systems. |
| Interactive props | `DOOR`, `ACTI`, `CONT`, `FURN`, `MISC`, `LIGH`, `TERM`, `TACT`, `BOOK` | They have models, but they also carry use, inventory, light, script or animation behaviour. The first slice renders static scenery, not usable objects. Treat refs with these bases as skipped and log them. |
| Water | `WATR`, `PWAT`, `XCLW`, `XCWT` | Placed `PWAT` quads are the visible surfaces in interiors and in exterior pools, sized from `OBND`, `XSCL` and `DATA`, and coloured by the `WATR` named in `DNAM`. Exterior automatic water still uses a simple grid-square plane at the resolved water height. Reflections, refraction, fog, waves and the final shader are later. |
| Environment | `CLMT`, `WTHR`, `REGN`, `IMGS`, `IMAD`, `LGTM` | Sky, weather, regions, image spaces and lighting templates are presentation systems. Use a fixed sun, ambient and fog value for the first render. |
| Navigation | `NAVM`, `NAVI` | Navmesh is for AI movement and later collision queries. Rendering does not need it, and player collision comes from terrain and mesh colliders. |
| Distant LOD | `TLOD`, `OFST`, group type 10 | Terrain and object LOD, settings files and chunk naming are covered by [distant terrain LOD](lod.md). Tree LOD is later. |
| Gameplay and story | `NPC_`, `CREA`, `LVLC`, `LVLN`, `LVLI`, `QUST`, `DIAL`, `INFO`, `PACK`, `IDLE`, `SCPT`, `PERK`, `GMST`, `GLOB`, `FACT`, `CLAS`, `RACE` | Actors, AI, quests, dialogue, perks and scripts have no bearing on the static render. |
| Items and inventory | `ARMO`, `ARMA`, `WEAP`, `AMMO`, `ALCH`, `INGR`, `KEYM`, `NOTE`, `COBJ`, `FLST` | They only appear as interactive references in a cell and are skipped with the props. |
| Audio and UI | `SOUN`, `MUSC`, `MESG`, `LSCR`, `MICN`, `IMOD` | No audio or interface in the slice. |

## Edge cases

- Compressed records. A record with flag `0x00040000` stores a four-byte uncompressed size followed by a zlib stream. Some local copies contain streams with a damaged Adler-32 checksum. A strict decoder rejects them, so decide whether to fall back to raw inflate or report the file as damaged.
- Extended subrecord size. An `XXXX` subrecord carries the real 32-bit size for the next subrecord and the next subrecord's size field is zero. A parser that ignores this will desynchronise on `WRLD` and other records.
- Record flags. Skip deleted records (`0x00000020`). Respect initially disabled (`0x00000800`) and persistent (`0x00000400`). The persistent flag does not change rendering, but persistent and temporary children both have to be read.
- FormID ownership. The high byte is the master index. Build the `MAST` list from `TES4` before resolving `NAME`, `TNAM`, `XESP` or `LTEX` references. For a single base-game master this is mostly bookkeeping, but it becomes essential as soon as a second plugin is loaded.
- Missing `LAND`. Not every exterior cell has one. Fall back to the worldspace default land height from `WRLD` `DNAM`, or to a flat plane at that height. Do not abort the cell load.
- Land quadrants. `XCLC` can hide individual quadrants. Respect those flags or the terrain will have holes where the original engine does not draw it.
- Cell children placement. Do not assume `LAND` is directly under group 6. Scan groups 6, 8 and 9 and accept `LAND` and `REFR` wherever they appear.
- Enable parents. `XESP` can point at a reference in another cell or at the player. If the parent is not loaded, log it and assume the reference is enabled; do not silently render everything.
- Scale. `XSCL` is common and can be zero, negative or large. Apply it to the model transform and to collision bounds. Negative scale needs a normal/triangle winding decision.
- Unsupported base records. A reference whose `NAME` is not one of `STAT`, `MSTT` or `SCOL` should be skipped with a counter and a log line, not treated as a parse error. This keeps the cell loading when it contains a door, a tree or a piece of clutter.
- Missing assets. A missing `MODL`, `LTEX` or `TXST` should produce a visible fallback or a skipped object, not a failed cell. The first slice should still boot with an incomplete data directory.
- Zero or bad references. `NAME` can be null or point at a deleted record. Drop the reference and keep going.
- Worldspace parent. Some worldspaces inherit land, water or climate from a parent. The main exterior worldspace does not, so the first slice can ignore parent use flags. If the target cell is in a child worldspace, add `WNAM`/`PNAM` handling.
- Endianness. PC data is little-endian. The original engine has big-endian paths for other platforms; the Linux and Windows slice does not need them.
- `MPCD`. This subrecord is not documented in the public record pages. The original engine reads it when landscape data is loaded, but the first render does not need it. Revisit if terrain collision or a precomputed landscape structure turns out to use it.

## Open questions

- `SCOL` placement is the main scope call. The base game's main exterior worldspace has under a thousand `SCOL` references, so cutting it is cheap visually but makes the static-mesh claim slightly weaker. Decide after the first cell render.
- `TREE` is 12% of references in the main worldspace and will be the largest visible gap. Confirm whether the chosen target cell is tree-heavy before declaring the slice visually acceptable.
- The exact exterior lighting path is not settled. `CELL` records in the main worldspace carry `LTMP` and `LNAM` even though they are exterior, while `WRLD` can carry `CNAM`. The first slice should use a fixed light rig; the final decision belongs to the lighting/render ticket.
- `MPCD` remains unclear. It is safe to ignore for the first mesh, but it should be checked before terrain collision is finalized.
- Some compressed records in local copies have bad checksums. It is not clear whether this is a repack artefact or common in retail data. The parser should have a deliberate policy either way.
- The target cell is not chosen yet. A dry, low-vegetation cell keeps `WATR`, `GRAS` and `TREE` out of the first slice; a river or forest cell pulls them back in.

## Sources

- Public format documentation, Fallout New Vegas pages: [records overview](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html), [groups](https://tes5edit.github.io/fopdoc/FalloutNV/Groups.html), [`TES4`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TES4.html), [`WRLD`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html), [`CELL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html), [`LAND`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html), [`REFR`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [`STAT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/STAT.html), [`MSTT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSTT.html), [`SCOL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SCOL.html), [`LTEX`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/LTEX.html), [`TXST`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TXST.html), [model subrecords](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Model.html), [`XESP`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/XESP.html), [`OBND`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/OBND.html).
- Original engine behaviour for group traversal, cell-child types, landscape data flags, reference scale and enable state, model data loading, and texture set loading. No implementation details are copied here.
- A read-only scan of the base game master for reference counts in the main exterior worldspace. The scan used only record headers and subrecord signatures; no data path is recorded.
