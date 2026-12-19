# Formats

Each page describes what a file format contains and the rules a parser must follow. Pages are written from the reference, public format documentation and observations of the retail game, then confirmed by parser tests.

| Format      | Purpose                              | Status                                                                                               |
| ----------- | ------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| ESM/ESP     | Plugins, records, groups, load order | [Documented](esm.md); reader implemented                                                             |
| BSA         | Asset archives                       | [Documented](bsa.md); reader implemented                                                             |
| DDS         | Textures                             | [Documented](dds.md); reader implemented                                                             |
| NIF         | Meshes, materials, scene graph       | [Container, nodes, shapes, geometry, materials, state and scene building documented](nif.md)         |
| KF          | Animations                           | Not documented yet                                                                                   |
| LAND        | Terrain                              | Not documented yet                                                                                   |
| NAVM        | Navmesh                              | Not documented yet                                                                                   |
| SCPT / SCDA | ObScript source and bytecode         | [Documented in ESM](esm.md#activators-scripts-and-quests); runtime subset implemented                |
| Menu XML    | XML tile menus and HUD               | Not documented yet                                                                                   |
| SAV         | Saves                                | Not documented yet                                                                                   |
| Audio       | Sound, music, voice, lip sync        | [Decoders, response data and voice naming documented](audio.md); decoder and mixer slice implemented |

A format page is added when its research ticket resolves. It states the facts, the edge cases and the test fixtures. It does not copy format text from another project.
