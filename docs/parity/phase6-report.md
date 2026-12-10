# Phase 6 report: settings, archives and asset pipeline

Phase 6 ticket: #260. The user approved this phase on 2026-12-10 after the test list passed; this page is the gate package.

## What is in place

- Typed `openfnv.toml` settings with defaults, unknown-key warnings and a stable hash.
- `openfnv settings check` and `doctor --full`.
- Archive mount order, loose-file precedence and invalidation-marker classification.
- `openfnv asset inspect --sample`.
- Language codepage and inventory.
- `openfnv data-audit` settings/archive/language lines.

## Verified on the reference install

`openfnv data-audit` keeps the Phase 5 counts and adds:

- settings hash `sha256:c74dd87d…`;
- archive order starting `Update.bsa`, then add-ons, then base archives;
- `language: english (windows-1252)`;
- `language inventory: strings=0 fonts=9 voice=61330 lip=60702 localized_plugins=0 lang_plugins=0`.

`openfnv doctor --full` reports no retail path and includes the OS, GPU adapter/backend/driver, plugin-set hash, archive order, language token and settings hash.

`openfnv asset inspect --sample` reports:

- `meshes\architecture\barracks\barracks01.nif`: nodes=2, shapes=10, collision_shapes=1;
- `textures\architecture\barracks\barracks01.dds`: 1024×1024, 11 levels;
- the cache hit returns identical bytes.

`openfnv settings check` shows the typed defaults; `width = 1920` and an unknown `future` key were tested in a temporary config.

## Open probes

- S1/S2/S3: original INI precedence and missing-key fallback. They remain reference facts, not our config format.
- S4/S5/S8: language token set, `_lang.esp` placement and localized-string decoding.
- S6: font slot coverage per language.
- S7: effective archive order on the retail runtime; the recorded order is a hypothesis.
- S9: `.nam`, `sTestFile` and `Plugins.txt` activation.
- S10: GMST default extraction is decided by ADR 0012 but not implemented yet.
- S11: Epic/Microsoft Store variants.
- S12: base-game scripts calling `GetINISetting`/`SetINISetting`.
- VRAM is not exposed by wgpu 29; the report says `vram=not-exposed`.

## User test

1. `openfnv settings check` — typed values, source and stable hash.
2. Change `[settings.display] width` and rerun — the value changes; add an unknown key — one warning.
3. `openfnv doctor --full` — no retail path; plugin-set hash, archive order, language and settings hash.
4. `openfnv data-audit` — Phase 5 counts plus settings/archive/language lines.
5. `openfnv asset inspect --sample` — NIF, DDS and cache-hit report.
6. Review the open probes above.
