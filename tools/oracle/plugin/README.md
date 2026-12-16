# Oracle capture plugin

`openfnv_oracle.dll` is the xNVSE plugin that runs a prepared job inside the retail
game and writes the trace that `tools/oracle` compares. It stays outside the Rust
workspace and uses only xNVSE's public plugin interface and the game's script
language. It reads no game memory.

## Build

```sh
python3 tools/oracle/plugin/build.py --output /tmp/openfnv-oracle.dll
```

The DLL is a self-contained 32-bit Windows library with undecorated
`NVSEPlugin_Query` and `NVSEPlugin_Load` exports. The build needs Nix for the
`pkgsCross.mingw32` compiler and `mcfgthread`.

## Install and configure

Copy the built DLL into the retail game's `Data\NVSE\Plugins` directory together
with a copy of `openfnv_oracle.ini.example` named `openfnv_oracle.ini`. Set `dir=`
to the capture directory passed to `runner.py --capture-dir`. Wine exposes `/` as
`Z:`, so a capture directory `/tmp/openfnv-oracle` is `Z:\tmp\openfnv-oracle`.
Keep the DLL, INI and all captured files outside the repository.

## Run

1. Prepare the job with `runner.py prepare --scenario ... --capture-dir ...`.
   An optional `auto.json` (written by `--menu-console`) loads the save after the
   menu appears and quits when the jobs finish; without it, load the scenario save
   yourself.
2. Start the game through xNVSE and load the scenario save. The plugin starts the
   first pending job in `jobs/` after the save loads, or after `start_frames` when
   an automatic run is active.
3. Wait for the trace in `out/<job>.<unix>.jsonl`. `runner.py wait` copies it to
   `traces/` with a manifest. A job is moved to `jobs/done/` only after its `end`
   line is written.
4. Compare the trace with `compare.py` against another trace or an OpenFNV
   candidate. Screenshots are saved under `shots/` as BMP with their dimensions and
   channel mean in the trace; they are diagnostic.

## Protocol

The plugin writes one JSON object per line:

- `{"kind":"start","job","plugin_version","nvse_version","runtime_version"}`
- `{"kind":"result","step","label","field","value"}` or `...,"error"`
- `{"kind":"screenshot","step","label","file","width","height","mean","foreground"}`
- `{"kind":"end","steps"}`

A step failure (an expression that does not compile or fails to call, a console
line that fails, or a screenshot that cannot capture the window) is recorded as an
error and the job continues. A missing `start` or `end` line means the game or
plugin did not finish the job: treat that as a failed capture, not as a parity
result. The plugin writes diagnostics to `plugin.log` in the capture directory.
