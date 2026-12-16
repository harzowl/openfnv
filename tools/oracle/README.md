# Oracle harness

The oracle runs a scripted scenario in the retail game and records what happened. The same scenario runs against OpenFNV. The comparator reports a pass or fail per result and per decomp function.

This is the harness, not the capture plugin. The plugin is an xNVSE plugin inside the retail game; it reads the job and writes JSON lines. The job format matches the existing capture protocol, so the harness can consume a capture from the plugin or from an OpenFNV run.

## Rules

- Raw captures, saves, screenshots and traces stay outside the repository. Use `OPENFNV_ORACLE_CAPTURE_DIR` or `--capture-dir`.
- Never commit a retail path, a capture, a save or a screenshot.
- The retail game is the ground truth. The maintainer runs it. The harness prepares the job and consumes the trace; it does not automate the retail graphical launch.
- A candidate trace that differs is a failure until a reviewer accepts a known difference.
- Visual comparison is diagnostic. Use it when the maintainer reports a visual mismatch; it is not a required gate.

## Scenario

A scenario is JSON with `name`, `title`, `start` and `steps`. A query step may name the decomp function it exercises; the comparator reports a per-function result.

```json
{
  "name": "smoke",
  "title": "Environment smoke",
  "start": "load the smoke save",
  "steps": [
    { "wait": 120 },
    { "console": "player.additem 0000000F 10" },
    {
      "query": "player.getitemcount 0000000F",
      "label": "gold",
      "field": "value"
    },
    {
      "query": "player.getav health",
      "label": "health",
      "field": "value",
      "tolerance": 0.01
    },
    { "screenshot": "smoke" }
  ]
}
```

A step is one of:

| Step         | Meaning                                                 |
| ------------ | ------------------------------------------------------- |
| `wait`       | Wait this many game loops.                              |
| `console`    | Run one console line.                                   |
| `query`      | Run a script expression and record `label` and `field`. |
| `screenshot` | Capture the game window with this label.                |
| `manual`     | Show text and wait for End.                             |
| `save`       | Run the console save command.                           |

A query may add `function` (`0x` plus eight hex digits) and `tolerance`. The plugin job does not carry those fields; the comparator uses them.

## Commands

```sh
# write the job and optional auto-run file
python3 tools/oracle/runner.py prepare \
  --scenario tools/oracle/scenarios/smoke.json \
  --capture-dir "$OPENFNV_ORACLE_CAPTURE_DIR" \
  --menu-console "load autosave"

# wait for the plugin's output and store it
python3 tools/oracle/runner.py wait \
  --scenario tools/oracle/scenarios/smoke.json \
  --capture-dir "$OPENFNV_ORACLE_CAPTURE_DIR" \
  --timeout 900

# compare the retail trace with a candidate trace
python3 tools/oracle/compare.py \
  --scenario tools/oracle/scenarios/smoke.json \
  --retail "$OPENFNV_ORACLE_CAPTURE_DIR/traces/smoke.retail.jsonl" \
  --candidate "$OPENFNV_ORACLE_CAPTURE_DIR/traces/smoke.openfnv.jsonl"
```

`runner.py run` combines prepare, an external `--launch` command and wait. The `--launch` command is for a candidate build such as OpenFNV; the retail game is started by the maintainer. Launch commands are environment-specific and are never committed.

## Capture plugin

The plugin source is [`plugin/openfnv_oracle.cpp`](plugin/openfnv_oracle.cpp), built with
`python3 tools/oracle/plugin/build.py --output /tmp/openfnv-oracle.dll`. Install the DLL
in the retail game's `Data\NVSE\Plugins` directory with an `openfnv_oracle.ini` copied
from `plugin/openfnv_oracle.ini.example` whose `dir=` is the capture directory passed as
`--capture-dir`; Wine maps `/` to `Z:`. Build, installation and run steps are in
[`plugin/README.md`](plugin/README.md).

The plugin runs in the retail game and writes the job's JSON lines. The job is in
`jobs/<name>.steps.json`; the output is in `out/<name>.<unix>.jsonl`. The plugin moves
a finished job to `jobs/done/` only after the end line. Step errors are recorded in the
trace and the job continues; a missing start or end line means the capture did not finish.
Screenshots are saved under `shots/` as BMP with width, height and channel mean in the
trace. The plugin logs diagnostics to `plugin.log`.

The plugin is a tool, not part of the engine. It must stay outside the Rust workspace.

## Per-function evidence

A query step that names a function is reported as:

```text
PASS 0x00401000 gold: 10 vs 10
FAIL 0x00401000 gold: 10 vs 9
```

The ledger row for that function names the scenario and label as its test, for example `tools/oracle/scenarios/goodsprings.json#gold`. A scenario that only loads a cell and takes a screenshot is an environment smoke test, not per-function evidence.
