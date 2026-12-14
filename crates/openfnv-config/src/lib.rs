#![deny(unsafe_code)]

//! Schema-generated application settings.
//!
//! Settings are declared once with [`OpenFnvConfig`]. The derive generates
//! clap arguments, environment variables, TOML parsing, `--set` handling and
//! the resolved settings type. Arguments win over `--set`, then environment
//! variables, then the config file, then defaults.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use etcetera::BaseStrategy as _;
use serde::de::DeserializeOwned;

pub use clap;
pub use openfnv_config_derive::{OpenFnvConfig, OpenFnvValueEnum};
pub use serde;
pub use toml;

/// One leaf setting exposed to `--set`.
#[derive(Debug, Clone, Copy)]
pub struct FieldMeta {
    /// Field name inside its section.
    pub key: &'static str,

    /// Generated long option.
    pub long: &'static str,

    /// Optional short option.
    pub short: Option<char>,
}

/// Why settings could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The config file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// File path.
        path: PathBuf,

        /// I/O error.
        source: std::io::Error,
    },

    /// The config file could not be parsed.
    #[error("cannot parse {path}: {source}")]
    Parse {
        /// File path.
        path: PathBuf,

        /// TOML error.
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

    /// `--set` named an unknown setting.
    #[error("unknown setting '{value}'; use a path such as paths.data_dir")]
    UnknownSetting {
        /// Dotted setting path that was not found.
        value: String,
    },

    /// A required setting was not provided by any source.
    #[error("missing required setting '{key}'")]
    Missing {
        /// Dotted setting path.
        key: String,
    },

    /// The command line was invalid.
    #[error(transparent)]
    Cli {
        /// Clap's error, including help and usage text.
        #[from]
        source: clap::Error,
    },
}

/// Returns the platform data directory for OpenFNV.
///
/// Follows the platform convention through `etcetera`, with a temporary
/// directory as the last resort when the home directory cannot be found.
#[must_use]
pub fn default_data_dir() -> PathBuf {
    etcetera::choose_base_strategy()
        .map(|strategy| strategy.data_dir().join("openfnv"))
        .unwrap_or_else(|_| std::env::temp_dir().join("openfnv"))
}

/// Replaces `--set KEY=VALUE` with the generated long option.
///
/// A dedicated CLI option wins over `--set` for the same field.
pub fn apply_set_args(
    args: Vec<OsString>,
    targets: &[(String, &'static str, Option<char>)],
) -> Result<Vec<OsString>, ConfigError> {
    let target_map: HashMap<&str, (&str, Option<char>)> = targets
        .iter()
        .map(|(key, long, short)| (key.as_str(), (*long, *short)))
        .collect();
    let (mut kept, pairs) = split_set_args(args)?;
    let mut values = HashMap::new();

    for pair in pairs {
        let (key, value) = pair.split_once('=').ok_or_else(|| ConfigError::SetFormat {
            value: pair.clone(),
        })?;
        let (long, _) =
            target_map
                .get(key)
                .copied()
                .ok_or_else(|| ConfigError::UnknownSetting {
                    value: key.to_string(),
                })?;
        values.insert((key.to_string(), long.to_string()), value.to_string());
    }

    for ((key, long), value) in values {
        let (_, short) = target_map[&key.as_str()];

        if has_dedicated(&kept, &long, short) {
            eprintln!("warning: --{long} overrides --set {key}");
            continue;
        }

        kept.push(OsString::from(format!("--{long}={value}")));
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

/// Rejects duplicate long names and short options at compile time.
///
/// The derive calls this from a constant, so a collision inside the settings
/// tree fails the build instead of panicking on the first run.
///
/// # Panics
///
/// Panics when two fields share a long name or a short option.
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

            if str_eq(a.long, b.long) {
                panic!("duplicate config option name; pick a different field name");
            }

            if let (Some(a), Some(b)) = (a.short, b.short)
                && a == b
            {
                panic!("duplicate config short option; remove one #[config(short)]");
            }

            right += 1;
        }

        left += 1;
    }
}

/// Compares two strings in a constant context.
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

/// Returns whether `args` already contains a dedicated option.
fn has_dedicated(args: &[OsString], long: &str, short: Option<char>) -> bool {
    let long_flag = format!("--{long}");
    let long_eq = format!("--{long}=");
    let short_flag = short.map(|short| format!("-{short}"));

    args.iter().any(|arg| {
        let arg = arg.to_string_lossy();
        arg == long_flag
            || arg.starts_with(&long_eq)
            || short_flag.as_ref().is_some_and(|short| {
                arg == *short
                    || arg.starts_with(&format!("{short}="))
                    || arg.starts_with(&format!("{short} "))
            })
    })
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

/// Parses a config document with its path in the error.
pub fn parse_config<T: DeserializeOwned>(text: &str, path: &Path) -> Result<T, ConfigError> {
    toml::from_str(text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })
}
