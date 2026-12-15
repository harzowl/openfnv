# Configuration

OpenFNV has one generated schema for engine and gameplay settings under
[ADR 0016](../adr/0016-own-settings-and-ini-provenance.md). OpenFNV does not read
or write the retail INI files; original setting names stay in the schema as
documentation metadata.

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
- `#[config(no_config)]`: removes TOML and `--set`; needs `cli` or `env`;
- `#[config(ini_field = "fSomeSettingFromINI")]`: records the original game
  setting name shown in the generated reference; it does not read retail INI
  files or change parsing or precedence;
- `#[config(conflict = ["other_field", ...])]`: marks boolean sibling fields in
  the same section as mutually exclusive. The relation is symmetric even when
  only one field lists it. Enabling both in config is rejected, and in-game
  enabling one disables the other; a disabled control lowers the opacity of its
  row and ignores clicks while its peer is enabled.

A `default = ...` expression supplies the readable default text for boolean,
integer, float, string and char literals and for `value_enum` variant paths such
as `default = Antialiasing::Off`, shown as `off`. Bare `default` infers `false`
or `0` for primitive booleans and numbers. Use `default_text = "..."` only when
the default is computed, comes from a runtime helper or needs prose, such as
`default_text = "platform data directory"`.

`cli` and `env` together give a setting all three surfaces. A config-only setting
has no flag and no environment variable; `--set` is its command-line form. This is
for tuning values that should not become part of the public flag surface.

The field name is the only name. A long option is kebab-case, an environment
suffix is upper-snake, a TOML key is the field name and a `--set` path is
`section.field`.

## In-game settings links

A section can link its fields into an in-game settings page with
`#[config(section, in_game = "Graphics")]`. Each linked field declares its UI
element with `ui = "toggle"`, `ui = "options"` or `ui = "slider"`; slider fields
also declare `min`, `max` and `step`, and may declare `format = "clock"` for
`hh:mm` display. A section can set the default `ui` (and slider range), and each
field can override it.

Field-level `in_game` overrides refine the section link:

- omitted: inherit the section's page;
- `in_game = false`: hide the field even when its section is linked;
- `in_game = "Display"`: move the field to another page;
- `in_game = "Graphics"`: link a field from a section with no default page.

```rust
/// Graphics options matching the retail display settings.
#[config(section, in_game = "Graphics", ui = "toggle")]
pub graphics: Graphics,

/// Multisample anti-aliasing mode.
#[config(value_enum, default = Antialiasing::Off, ui = "options")]
pub antialiasing: Antialiasing,

/// Internal counter hidden from in-game settings.
#[config(default = 0, in_game = false)]
pub capture_counter: u32,

/// Slider override with explicit bounds.
#[config(
    default = 0.5,
    ui = "slider",
    min = 0.0,
    max = 1.0,
    step = 0.05
)]
pub brightness: f32,
```

Conflict metadata also drives the in-game disabled state: a toggle whose peer is
enabled dims its label, switch track and knob, and clicks on it are ignored.

The resolved in-game pages are generated from the same schema metadata, so
moving or hiding a field never needs a separate UI list.

Value labels live on the enum variant with `#[value(label = "2x")]` and become
part of `FieldMeta.values`; `OpenFnvValueEnum` also generates `Display` and
`FromStr` from the same variant list. UI code reads the label metadata and
parses through the enum instead of building its own spelling table.

The config derive also generates `Default` from the declared config defaults and
schema-path accessors (`in_game_value`/`set_in_game_value`) for linked boolean
and value-enum fields. App startup moves the loaded `Settings` into a runtime
resource without naming its fields, and in-game controls store only the section
and field keys. Removing a field removes its config surface, metadata, default
and runtime accessors together; only the consumer's semantic effect code reads
the field itself.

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
2. Load `<config-dir>/openfnv/openfnv.toml` unless `--config` or
   `OPENFNV_CONFIG` names a different file. The config file is independent of the
   data directory.
3. Apply `--set`, then validate required fields and defaults. `paths.data_dir`
   only controls where logs, saves and traces are written.

A missing default file is ignored. A missing file named by `--config` or
`OPENFNV_CONFIG` is an error. The config file cannot move itself.

All generated command-line options are optional at parse time, so the loader can
locate the file before it validates required values. A missing required value
reports its dotted path, for example `paths.game_data_dir`.

## Errors

- Unknown `--set` path or TOML key: fail with the closest known path when one is
  close enough, otherwise point at `--help`.
- Missing required setting: name the dotted path.
- Duplicate long name, environment alias or short option: fail the build.
- Invalid conflict declaration: fail the build when a section, non-boolean field,
  unknown sibling or self-reference is named.
- Two conflicting settings enabled at load: fail with both dotted paths.
- Missing, name-only or duplicate doc description: fail the build.
- Default with no inferable text and no explicit `default_text`: fail the build,
  because the generated reference would otherwise have no readable default.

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
2. Give it a real doc description. Literal and enum-path defaults infer their
   text automatically; add `default_text` only for computed defaults or prose.
3. Add `cli` or `env` only when it should have those surfaces.
4. Add its semantic effect where the consumer reads the settings resource; do not
   hand-wire startup, runtime resources or in-game controls.
5. Regenerate the reference and run the checks:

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
