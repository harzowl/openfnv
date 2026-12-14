# Tools

Development tools are Python 3 with the standard library. They never run inside the game binary and never modify a game installation.

## `check.sh`

Runs the full local check: the same commands as the CI workflows, inside the pinned dev shell. The pre-push hook calls it; it has no skip switch.

```sh
tools/check.sh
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

## Oracle harness

`tools/oracle/` contains the scenario format, the capture runner and the trace comparator. The retail capture plugin is an xNVSE plugin outside the Rust workspace. Captures live outside the repository and are never published.

See [tools/oracle/README.md](oracle/README.md).
