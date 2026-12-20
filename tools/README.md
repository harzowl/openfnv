# Tools

Development tools are Python 3 with the standard library. They never run inside the game binary and never modify a game installation.

## `check.sh`

Runs the full local check: the same commands as the CI workflows, inside the pinned dev shell. Run it manually before or alongside a pull request; it has no skip switch.

```sh
tools/check.sh
```

`tools/format.sh` wraps the shared formatting helper in the `docs/repo-kit` submodule. `tools/check.sh` delegates to the shared check entrypoint; repository-specific parity, layout, test and nextest steps live in `.repo-kit/checks.d/`, and `.repo-kit/hooks/lint-commands.sh` is the shared source for `tools/lint.sh` and the check hook.

## Directory layout

The shared directory layout checker runs from `tools/check.sh` and `tools/lint.sh` with `directory_layout.toml`. It enforces the direct source-file budget and rejects numbered sibling chunks unless the owning directory is explicitly exempt. Run it directly with:

```sh
python3 docs/repo-kit/helpers/python/directory_layout.py --root . --config directory_layout.toml
```

## Parity guard

`tools/parity/guard.py` runs from the commit-msg hook. It requires a staged ledger update or a `Parity:` trailer when a Rust file named by a covered row changes.

## `trace_report.py`

Summarises a Trace Event Format report from an OpenFNV run.

```sh
python3 tools/trace_report.py trace.json
python3 tools/trace_report.py trace.json --frames
python3 tools/trace_report.py trace.json --after 20
python3 tools/trace_report.py trace.json --span build_world_scene
```

See [diagnostics](../docs/design/diagnostics.md) for levels, the data directory
and the tracing guardrails.

## Parity ledger

The ledger generator, baseline writer and checker.

```sh
python3 tools/parity/ledger.py generate --reference "$OPENFNV_REFERENCE_DIR"
python3 tools/parity/ledger.py baseline
python3 tools/parity/ledger.py check
```

The guide is [docs/parity/ledger.md](../docs/parity/ledger.md).
