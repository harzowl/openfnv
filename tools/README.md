# Tools

Development tools are Python 3 with the standard library. They never run inside the game binary and never modify a game installation.

## `trace_report.py`

Summarises a Trace Event Format report from an OpenFNV run.

```sh
python3 tools/trace_report.py trace.json
python3 tools/trace_report.py trace.json --after 20
python3 tools/trace_report.py trace.json --span spawn_model
python3 tools/trace_report.py trace.json --frames
```

## Parity ledger

The ledger generator, baseline writer and checker.

```sh
python3 tools/parity/ledger.py generate --reference "$OPENFNV_REFERENCE_DIR"
python3 tools/parity/ledger.py baseline
python3 tools/parity/ledger.py check
```

The guide is [docs/parity/ledger.md](../docs/parity/ledger.md).

## Oracle tools

The retail oracle runner and comparison tools land here when the oracle harness resolves. Their captures live outside the repository and are never published.
