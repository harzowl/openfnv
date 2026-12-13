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

## Oracle tools

The retail oracle runner and comparison tools land here when the oracle harness resolves. Their captures live outside the repository and are never published.
