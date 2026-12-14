# Configuration

OpenFNV has one schema for its own engine settings. Game settings are separate:
during parity they come from the retail INI files under [ADR 0008](../adr/0008-parity-ini-configuration.md).
The schema here covers paths and diagnostics, not Fallout gameplay options.

## One definition, five surfaces

A settings type derives `OpenFnvConfig` and declares each field once:

```rust
#[derive(OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "openfnv.toml")]
struct Diagnostics {
    /// Which trace event groups to record.
    #[config(value_enum, implicit = TraceTargets::All, default)]
    trace: TraceTargets,

    /// Trace report path.
    trace_out: Option<PathBuf>,
}
```

The derive generates:

| Surface     | Name rule                                  | Example                              |
| ----------- | ------------------------------------------ | ------------------------------------ |
| Long option | kebab-case field name                      | `--trace-out <TRACE_OUT>`            |
| Short       | opt-in `#[config(short)]`, first letter    | `-c` for `config`                    |
| Environment | `OPENFNV_` plus upper-snake field name     | `OPENFNV_TRACE_OUT`                  |
| TOML        | section from the parent field, key = field | `[diagnostics]` `trace_out = "..."`  |
| `--set`     | dotted section and field                   | `--set diagnostics.trace_out=/tmp/t` |

The field name is the only name. A long option, environment variable and TOML
key all follow from it, so a rename updates every surface at once. The root
struct declares the prefix and file name once:

```rust
#[config(prefix = "OPENFNV", file = "openfnv.toml")]
```

`--config` and `--set` are generated and are not schema fields.

## Precedence

Highest to lowest:

1. a dedicated command-line option, such as `--trace cpu`;
2. `--set diagnostics.trace=cpu`;
3. `OPENFNV_TRACE=cpu`;
4. `[diagnostics] trace = "cpu"` in the config file;
5. the compiled default.

A dedicated option wins over `--set` for the same field. The loader reports the
winner on stderr and keeps the dedicated value.

## Loading

1. Parse command-line arguments and environment variables.
2. Resolve the data directory from `--data-dir`, `OPENFNV_DATA_DIR` or the
   platform data directory. `--set paths.data_dir=...` also counts as a command
   line value for this step.
3. Load `<data-dir>/openfnv.toml` unless `--config` or `OPENFNV_CONFIG` names a
   different file.
4. Apply `--set`, then validate required fields and defaults.

A missing default file is ignored. A missing file named by `--config` or
`OPENFNV_CONFIG` is an error. The config file cannot change the data directory
that was used to find it.

All generated command-line options are optional at parse time, so the loader can
locate the file before it validates required values. A missing required value
reports its dotted path, for example `paths.game_data_dir`.

## Errors

- Unknown TOML key: fail with the file path and key.
- Unknown `--set` path: list the accepted path shape and the offending value.
- Missing required setting: name the dotted path.
- Duplicate long name or short option: fail the build. The check runs in a
  constant, not at startup.
- Missing or name-only doc description: fail the build. Every field and every
  enum variant needs a real description.

## Help

`--help` is the canonical reference. It is generated from the same schema and
shows the description, environment alias and, for value enums, the possible
values:

```text
--trace [<TRACE>]
    Which trace event groups to record.

    Possible values:
    - off:   Tracing is disabled.
    - all:   Record every OpenFNV span and frame.
    - cpu:   Record CPU-side spans and frames.
    - gpu:   Record only render spans and frames.
    - frame: Record only frame durations.
```

Help uses colour on a terminal and plain text when piped. The help snapshot test
renders with `ColorChoice::Never`, so it stays stable. Environment values are
hidden so a snapshot never contains a user's paths.

## Engine settings

The current schema has two sections:

```toml
[paths]
game_data_dir = "/path/to/Fallout New Vegas/Data"
data_dir = "/home/user/.local/share/openfnv"

[diagnostics]
trace = "off"
# trace_out = "/tmp/OpenFNV.json"
```

`paths.game_data_dir` is required. `paths.data_dir` defaults to the platform data
directory. `diagnostics.trace` is `off`, `all`, `cpu`, `gpu` or `frame`; a bare
`--trace` means `all`. `diagnostics.trace_out` defaults to a timestamped file
under `<data-dir>/traces/`.
