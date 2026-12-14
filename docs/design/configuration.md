# Configuration

OpenFNV has one schema for its own engine settings. Game settings are separate:
during parity they come from the retail INI files under [ADR 0008](../adr/0008-parity-ini-configuration.md).
The schema here covers paths and diagnostics, not Fallout gameplay options.

The current sections, flags, environment aliases, TOML keys and defaults live in
the generated [configuration reference](../configuration.md). This page explains
how the framework works; it does not repeat that inventory.

## One definition

A settings type derives `OpenFnvConfig` and declares each field once:

```rust
/// Every engine setting for the game executable.
#[derive(OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "openfnv.toml", title = "OpenFNV")]
pub struct Settings {
    /// Filesystem paths used by OpenFNV.
    #[config(section)]
    pub paths: Paths,
}

/// Filesystem paths used by OpenFNV.
#[derive(OpenFnvConfig)]
pub struct Paths {
    /// Directory containing FalloutNV.esm and the game archives.
    #[config(cli, env, required)]
    pub game_data_dir: PathBuf,
}
```

The default surface is TOML plus `--set`. A field opts into more:

- no attributes: TOML key and `--set section.field=value`;
- `#[config(cli)]`: dedicated long option; `short` requires this;
- `#[config(env)]`: `OPENFNV_<FIELD>` environment alias;
- `#[config(short)]`: short option derived from the field name;
- `#[config(no_config)]`: removes TOML and `--set`; needs `cli` or `env`.

`cli` and `env` together give a setting all three surfaces. A config-only setting
has no flag and no environment variable; `--set` is its command-line form. This is
for tuning values that should not become part of the public flag surface.

The field name is the only name. A long option is kebab-case, an environment
suffix is upper-snake, a TOML key is the field name and a `--set` path is
`section.field`.

## Precedence and conflicts

1. dedicated command-line option;
2. `--set section.field=value`;
3. `OPENFNV_*` environment variable;
4. `[section] field = ...` in the config file;
5. compiled default.

A dedicated option and `--set` for the same field are rejected together:

```sh
$ openfnv --game-data-dir /cli --set paths.game_data_dir=/set
error: --set paths.game_data_dir duplicates --game-data-dir; pass one or the other
```

A config-only field accepts `--set` because it has no dedicated option.

## Loading

1. Parse command-line arguments and environment variables.
2. Resolve the data directory from `--data-dir`, `OPENFNV_DATA_DIR` or the
   platform data directory. `--set paths.data_dir=...` changes the resolved
   setting after the file is located, not the path used to find the file.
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

- Unknown `--set` path or TOML key: fail with the closest known path when one is
  close enough, otherwise point at `--help`.
- Missing required setting: name the dotted path.
- Duplicate long name, environment alias or short option: fail the build.
- Missing, name-only or duplicate doc description: fail the build.
- Default without `default_text`: fail the build, because the generated reference
  would otherwise have no readable default.

## Generated reference

`docs/configuration.md` is generated from the schema. Its field descriptions,
defaults and possible values come from the same doc comments and attributes that
drive `--help`.

```sh
cargo run -p xtask -- config-doc          # write
cargo run -p xtask -- config-doc --check  # fail when stale
```

`xtask check` runs the check, and the pre-commit and pre-push hooks run
`xtask check`. A schema change without a regenerated reference cannot be
committed.

Do not copy the current section, field, flag, default or value list into a
hand-written page. Link to `docs/configuration.md` instead. That is the rule in
[CONTRIBUTING.md](../../CONTRIBUTING.md): write references, not current state.

## Adding a setting

1. Add the field to the schema in `crates/openfnv-settings/src/lib.rs`.
2. Give it a real doc description. If it has a default, add `default_text`.
3. Add `cli` or `env` only when the setting should have those surfaces.
4. Regenerate the reference and run the checks:

```sh
cargo run -p xtask -- config-doc
cargo test -p openfnv-settings
cargo test -p openfnv-config
```

Example:

```rust
/// Directory where downloaded game data is cached.
///
/// Used by the asset source; logs and traces stay in `paths.data_dir`.
#[config(cli, env, required)]
pub download_dir: PathBuf,
```

```sh
openfnv --download-dir /data --game-data-dir /game
OPENFNV_DOWNLOAD_DIR=/data openfnv --game-data-dir /game
openfnv --set paths.download_dir=/data --game-data-dir /game
```
