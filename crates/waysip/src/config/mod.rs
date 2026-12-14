//! `config.toml`: the overlay's font, under the command line's flags.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

#[cfg(test)]
mod tests;

/// The config file's keys; any other key is an error.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileConfig {
    /// As `-F`: a family name, or the path of a font file.
    pub font: Option<String>,
    /// As `-S`.
    pub font_size: Option<i32>,
}

/// A config file that can't be used (exit code 2).
#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum ConfigError {
    /// It couldn't be read.
    #[error("Can't read the config file {}: {reason}", path.display())]
    Read { path: PathBuf, reason: String },
    /// It isn't valid TOML, or has a key or value waysip doesn't take.
    #[error("Invalid config file {}: {reason}", path.display())]
    Parse { path: PathBuf, reason: String },
}

/// `$XDG_CONFIG_HOME/waysip/config.toml`, or `$HOME/.config/waysip/config.toml` without it;
/// `None` without either. `var` gives the environment.
pub(crate) fn default_path(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let non_empty = |name| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    non_empty("XDG_CONFIG_HOME")
        .or_else(|| non_empty("HOME").map(|home| home.join(".config")))
        .map(|dir| dir.join("waysip").join("config.toml"))
}

/// The config at `path`; the defaults when there is no file.
///
/// # Errors
///
/// [`ConfigError`] when it can't be read or parsed.
pub(crate) fn load(path: &Path) -> Result<FileConfig, ConfigError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(FileConfig::default()),
        Err(e) => {
            return Err(ConfigError::Read {
                path: path.to_path_buf(),
                reason: e.to_string(),
            });
        }
    };
    toml::from_str(&text).map_err(|e| ConfigError::Parse {
        path: path.to_path_buf(),
        reason: e.message().to_owned(),
    })
}
