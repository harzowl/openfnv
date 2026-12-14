#![deny(unsafe_code)]

//! Schema-generated application settings.
//!
//! Settings are declared once with [`OpenFnvConfig`]. The default surface is
//! TOML plus `--set`; a field opts into a dedicated command-line option with
//! `#[config(cli)]` and into an environment alias with `#[config(env)]`.
//!
//! Priority is dedicated option, then `--set`, then environment, then TOML,
//! then the compiled default. A dedicated option and `--set` for the same
//! field are rejected together instead of silently choosing one.
//!
//! ```no_run
//! #[derive(openfnv_config::OpenFnvConfig)]
//! #[config(prefix = "OPENFNV", file = "openfnv.toml", title = "Example")]
//! struct Settings {
//!     /// Directory containing the game data.
//!     #[config(cli, env, required)]
//!     game_data_dir: std::path::PathBuf,
//! }
//!
//! let settings = Settings::load().expect("settings");
//! println!("{}", settings.game_data_dir.display());
//! ```

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use etcetera::BaseStrategy as _;
use serde::de::DeserializeOwned;

pub use clap;
pub use openfnv_config_derive::{OpenFnvConfig, OpenFnvValueEnum};
pub use serde;
pub use toml;

/// One accepted spelling and the help text shown for it in CLI help and the
/// generated reference.
#[derive(Debug, Clone, Copy)]
pub struct ValueMeta {
    /// Kebab-case spelling written in TOML and after `--set`.
    pub name: &'static str,

    /// Description from the variant's doc comment, shown in help and the reference.
    pub help: &'static str,
}

/// One leaf in the flattened settings tree.
#[derive(Debug, Clone, Copy)]
pub struct FieldMeta {
    /// Key within its section, for example `trace` in `diagnostics.trace`.
    pub key: &'static str,

    /// Long option without dashes, when the field opted into `cli`.
    pub long: Option<&'static str>,

    /// Short option, when the field opted into `cli` and `short`.
    pub short: Option<char>,

    /// Environment suffix without the root prefix, when the field opted into `env`.
    pub env: Option<&'static str>,

    /// Field documentation, shared by help and the generated reference.
    pub docs: &'static str,

    /// Whether the field has no default and must be supplied.
    pub required: bool,

    /// Human-readable default, when one exists.
    pub default: Option<&'static str>,

    /// Accepted values, when the field is a settings enum.
    pub values: &'static [ValueMeta],

    /// Whether the field belongs in TOML and `--set`.
    pub config: bool,

    /// Whether the dedicated flag may appear without a value.
    pub implicit: bool,
}

/// One `[section]` in the generated reference and a prefix in every `--set` path.
#[derive(Debug, Clone, Copy)]
pub struct SectionMeta {
    /// TOML section name and `--set` prefix.
    pub key: &'static str,

    /// Text rendered under the section heading in the generated reference.
    pub docs: &'static str,

    /// Leaf settings in declaration order.
    pub fields: &'static [FieldMeta],
}

/// Why settings could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// I/O failure opening or reading a config file, separate from parse errors.
    #[error("cannot read {path}: {source}")]
    Read {
        /// Path shown in the error so callers can report the file that failed.
        path: PathBuf,

        /// Original I/O failure, preserved so callers can inspect the kind.
        source: std::io::Error,
    },

    /// TOML syntax or structure failure, separate from filesystem errors.
    #[error("cannot parse {path}: {source}")]
    Parse {
        /// Path shown in the error so callers can report the file that failed.
        path: PathBuf,

        /// Parser error with the line and column that rejected the document.
        source: toml::de::Error,
    },

    /// `--set` appeared without a value.
    #[error("--set needs KEY=VALUE")]
    SetMissingValue,

    /// `--set` had no `=`.
    #[error("--set expects KEY=VALUE, got '{value}'")]
    SetFormat {
        /// Pair exactly as the user wrote it.
        value: String,
    },

    /// A `--set` path matched no field in the schema.
    #[error("unknown setting '{value}'{hint}")]
    UnknownSetting {
        /// Dotted setting path that was not found.
        value: String,

        /// Suggestion or fallback text after the quoted path.
        hint: String,
    },

    /// A TOML key named an unknown setting.
    #[error("cannot parse {path}: unknown setting '{value}'{hint}")]
    UnknownConfigKey {
        /// Config file that contained the key.
        path: PathBuf,

        /// Dotted setting path that was not found.
        value: String,

        /// Suggestion or fallback text after the quoted path.
        hint: String,
    },

    /// A required setting was not provided by any source.
    #[error("missing required setting '{key}'")]
    Missing {
        /// Dotted setting path.
        key: String,
    },

    /// A dedicated option and `--set` target the same field.
    #[error("--set {path} duplicates --{option}; pass one or the other")]
    SetConflicts {
        /// Dotted setting path passed to `--set`.
        path: String,

        /// Dedicated long option supplied on the same command line.
        option: &'static str,
    },

    /// The command line was invalid.
    #[error(transparent)]
    Cli {
        /// Clap's error, including help and usage text.
        #[from]
        source: clap::Error,
    },
}

/// Returns the platform config directory for OpenFNV.
///
/// The config file lives here, separately from logs, saves and traces. Follows
/// the platform convention through `etcetera`, with a temporary directory as
/// the last resort when the home directory cannot be found.
#[must_use]
pub fn default_config_dir() -> PathBuf {
    etcetera::choose_base_strategy()
        .map(|strategy| strategy.config_dir().join("openfnv"))
        .unwrap_or_else(|_| std::env::temp_dir().join("openfnv"))
}

/// Joins `file` onto `default_config_dir`; the file need not exist.
#[must_use]
pub fn default_config_path(file: &str) -> PathBuf {
    default_config_dir().join(file)
}

/// Returns the platform data directory for OpenFNV.
///
/// Logs, saves and trace reports live here, separately from configuration.
#[must_use]
pub fn default_data_dir() -> PathBuf {
    etcetera::choose_base_strategy()
        .map(|strategy| strategy.data_dir().join("openfnv"))
        .unwrap_or_else(|_| std::env::temp_dir().join("openfnv"))
}

/// Replaces `--set KEY=VALUE` with hidden clap arguments.
///
/// The hidden arguments give `--set` the same parsers as dedicated options
/// without showing a second flag in help. Callers resolve the conflict between a
/// dedicated option and `--set` after parsing, because clap knows whether the
/// value came from a flag or from the environment.
///
/// ```text
/// args    = ["openfnv", "--set", "paths.data_dir=/data"]
/// targets = ["paths.data_dir"]
/// result  = ["openfnv", "--set.paths.data_dir=/data"]
/// ```
pub fn apply_set_args(
    args: Vec<OsString>,
    targets: &[String],
) -> Result<Vec<OsString>, ConfigError> {
    let (mut kept, pairs) = split_set_args(args)?;
    let mut values = HashMap::new();

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| ConfigError::SetFormat {
            value: pair.clone(),
        })?;

        if !targets.iter().any(|target| target == key) {
            return Err(unknown_setting(key, targets));
        }

        values.insert(key.to_string(), value.to_string());
    }

    for (key, value) in values {
        kept.push(OsString::from(format!("--set.{key}={value}")));
    }

    Ok(kept)
}

/// Separates `--set` pairs from the arguments passed to clap.
fn split_set_args(args: Vec<OsString>) -> Result<(Vec<OsString>, Vec<String>), ConfigError> {
    let mut pairs = Vec::new();
    let mut kept = Vec::new();
    let mut iter = args.into_iter();
    kept.push(iter.next().unwrap_or_else(|| OsString::from("openfnv")));

    while let Some(arg) = iter.next() {
        if arg == "--set" {
            pairs.push(
                iter.next()
                    .ok_or(ConfigError::SetMissingValue)?
                    .to_string_lossy()
                    .into_owned(),
            );
        } else if let Some(value) = arg.to_str().and_then(|arg| arg.strip_prefix("--set=")) {
            pairs.push(value.to_string());
        } else {
            kept.push(arg);
        }
    }

    Ok((kept, pairs))
}

/// Builds the unknown-setting error with the closest candidate.
fn unknown_setting(value: &str, candidates: &[String]) -> ConfigError {
    ConfigError::UnknownSetting {
        value: value.to_string(),
        hint: suggestion_hint(value, candidates),
    }
}

/// Builds the unknown-key error for a config file.
fn unknown_config_key(value: &str, candidates: &[String], path: &Path) -> ConfigError {
    ConfigError::UnknownConfigKey {
        path: path.to_path_buf(),
        value: value.to_string(),
        hint: suggestion_hint(value, candidates),
    }
}

/// Returns the suffix after the quoted path: a suggestion or a `--help`
/// pointer.
fn suggestion_hint(value: &str, candidates: &[String]) -> String {
    suggest(value, candidates).map_or_else(
        || "; run --help to list settings".to_string(),
        |suggestion| format!("; did you mean '{suggestion}'?"),
    )
}

/// Picks the highest-scoring Jaro–Winkler candidate above `0.82`.
fn suggest(value: &str, candidates: &[String]) -> Option<String> {
    candidates
        .iter()
        .map(|candidate| (strsim::jaro_winkler(value, candidate), candidate))
        .filter(|(score, _)| *score > 0.82)
        .max_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, candidate)| candidate.clone())
}

/// Appends one field to the compile-time uniqueness buffer.
///
/// # Panics
///
/// Panics when the settings tree holds more fields than the buffer allows.
pub const fn push_field(buf: &mut [Option<FieldMeta>], len: &mut usize, field: FieldMeta) {
    assert!(
        *len < buf.len(),
        "too many settings; raise the config field limit"
    );
    buf[*len] = Some(field);
    *len += 1;
}

/// Rejects duplicate long names, environment names and short options.
///
/// The derive calls this from a constant, so a collision inside the settings
/// tree fails the build instead of panicking on the first run.
///
/// # Panics
///
/// Panics when two fields share a long name, environment suffix or short option.
pub const fn validate_unique(fields: &[Option<FieldMeta>], len: usize) {
    let mut left = 0;

    while left < len {
        let Some(a) = fields[left] else {
            panic!("settings field buffer is not contiguous");
        };
        let mut right = left + 1;

        while right < len {
            let Some(b) = fields[right] else {
                panic!("settings field buffer is not contiguous");
            };

            if let (Some(left), Some(right)) = (a.long, b.long)
                && str_eq(left, right)
            {
                panic!("duplicate config option name; pick a different field name");
            }

            if let (Some(left), Some(right)) = (a.env, b.env)
                && str_eq(left, right)
            {
                panic!("duplicate config environment name; rename one field");
            }

            if let (Some(left), Some(right)) = (a.short, b.short)
                && left == right
            {
                panic!("duplicate config short option; remove one #[config(short)]");
            }

            right += 1;
        }

        left += 1;
    }
}

/// Byte-wise equality usable in a `const fn`, where `str::eq` is not.
const fn str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();

    if left.len() != right.len() {
        return false;
    }

    let mut index = 0;

    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }

        index += 1;
    }

    true
}

/// Reads a config file.
///
/// A missing default file is allowed; a missing explicit file is an error.
pub fn read_config(path: &Path, explicit: bool) -> Result<Option<String>, ConfigError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && !explicit => Ok(None),
        Err(source) => Err(ConfigError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Parses a config document after validating every key against the schema.
///
/// The schema-aware pass turns `deny_unknown_fields` into a dotted path with a
/// suggestion, so a misspelled TOML key fails the same way as a misspelled
/// `--set` path.
pub fn parse_config<T: DeserializeOwned>(
    text: &str,
    path: &Path,
    known: &[String],
) -> Result<T, ConfigError> {
    let value: toml::Value = toml::from_str(text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    let mut found = Vec::new();
    flatten_keys("", &value, &mut found);

    for key in found {
        if !known
            .iter()
            .any(|known| known == &key || known.starts_with(&format!("{key}.")))
        {
            return Err(unknown_config_key(&key, known, path));
        }
    }

    toml::from_str(text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

/// Collects every table and leaf path from a TOML value.
fn flatten_keys(prefix: &str, value: &toml::Value, out: &mut Vec<String>) {
    let Some(table) = value.as_table() else {
        if !prefix.is_empty() {
            out.push(prefix.to_string());
        }

        return;
    };

    for (key, child) in table {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };

        if child.is_table() {
            out.push(path.clone());
        }

        flatten_keys(&path, child, out);
    }
}

mod markdown;

pub use markdown::render_markdown;
