//! Errors returned when loading or validating `nudge.toml`.

use std::io;
use std::path;

use globset;
use regex_lite;
use thiserror;
use toml;

/// Why `nudge.toml` could not be loaded or parsed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The file exists but could not be read.
  #[error("cannot read {path}: {source}")]
  Read {
    /// The config file.
    path: path::PathBuf,
    /// What reading it failed with.
    source: io::Error,
  },
  /// The file is not valid TOML, or has unknown keys.
  #[error(transparent)]
  Parse(#[from] toml::de::Error),
  /// A `files` entry is not a valid glob.
  #[error("bad glob `{glob}`: {source}")]
  Glob {
    /// The glob as written.
    glob: String,
    /// What parsing it failed with.
    source: globset::Error,
  },
  /// A `[[deny]]` pattern is not a valid regex.
  #[error("bad pattern `{pattern}`: {source}")]
  Pattern {
    /// The pattern as written.
    pattern: String,
    /// What parsing it failed with.
    source: regex_lite::Error,
  },
  /// A command is empty or has an unclosed quote.
  #[error("cannot split `{run}` into words")]
  Run {
    /// The command as written.
    run: String,
  },
  /// A `[[command]]` has neither `format` nor `check`.
  #[error("a [[command]] for {files:?} needs `format` or `check`")]
  Command {
    /// Its globs.
    files: Vec<String>,
  },
}
