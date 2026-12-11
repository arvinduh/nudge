//! The user's config: which tools run, and which shell commands agents may
//! not run.
//!
//! The file is `$XDG_CONFIG_HOME/nudge/nudge.toml`, else
//! `~/.config/nudge/nudge.toml`. Without one, nudge checks nothing. Raw TOML
//! schema structs live in `raw`, error types in `error`.

mod error;
mod raw;

use std::env;
use std::fs;
use std::io;
use std::path;

use globset;
use regex_lite;
#[cfg(feature = "schema")]
use schemars;
#[cfg(feature = "schema")]
use serde_json;
use shlex;
use toml;
use tools;

pub use error::Error;

/// A shell command pattern to refuse.
struct Deny {
  /// Searched for anywhere in the command line.
  pattern: regex_lite::Regex,
  /// What the agent is told instead.
  reason: String,
}

/// Everything nudge checks. The default config checks nothing.
#[derive(Default)]
pub struct Config {
  /// The tools, in the order they run.
  tools: Vec<Box<dyn tools::Tool>>,
  /// Shell commands to refuse.
  deny: Vec<Deny>,
  /// What in the file was ignored, for the person.
  warnings: Vec<String>,
}

impl Config {
  /// Parses config text.
  ///
  /// # Errors
  ///
  /// Returns the first invalid key, glob, pattern or command.
  pub fn parse(text: &str) -> Result<Self, Error> {
    let raw: raw::Raw = toml::from_str(text)?;
    let warnings = raw
      .tools
      .unknown
      .keys()
      .map(|name| format!("unknown tool `{name}` in [tools], ignored"))
      .collect();
    let mut list = build_tools(raw.tools);
    for command in raw.command {
      list.push(Box::new(command_tool(command)?));
    }
    let deny = raw
      .deny
      .into_iter()
      .map(|deny| {
        let pattern =
          regex_lite::Regex::new(&deny.pattern).map_err(|source| {
            Error::Pattern {
              pattern: deny.pattern.clone(),
              source,
            }
          })?;
        Ok(Deny {
          pattern,
          reason: deny.reason,
        })
      })
      .collect::<Result<Vec<Deny>, Error>>()?;
    Ok(Self {
      tools: list,
      deny,
      warnings,
    })
  }

  /// Keeps only the `[[deny]]` rules that still read cleanly from text that
  /// `parse` rejected, so a broken config never turns the denials off. Tools
  /// are dropped; bad entries are skipped.
  #[must_use]
  pub fn salvage(text: &str) -> Self {
    let Ok(table) = text.parse::<toml::Table>() else {
      return Self::default();
    };
    let Some(toml::Value::Array(entries)) = table.get("deny") else {
      return Self::default();
    };
    let deny = entries
      .iter()
      .filter_map(|entry| {
        let pattern = entry.get("match")?.as_str()?;
        let reason = entry.get("reason")?.as_str()?;
        Some(Deny {
          pattern: regex_lite::Regex::new(pattern).ok()?,
          reason: reason.to_owned(),
        })
      })
      .collect();
    Self {
      deny,
      ..Self::default()
    }
  }

  /// Loads the config file at `path`. A missing file is an empty config.
  ///
  /// # Errors
  ///
  /// Returns why an existing file could not be read or parsed.
  pub fn load(path: &path::Path) -> Result<Self, Error> {
    Self::parse(&read(path)?)
  }

  /// Loads like `load`, but a file that can't be parsed still yields its
  /// `[[deny]]` rules (see `salvage`), alongside why the rest was dropped.
  #[must_use]
  pub fn load_salvaging(path: &path::Path) -> (Self, Option<Error>) {
    let text = match read(path) {
      Ok(text) => text,
      Err(err) => return (Self::default(), Some(err)),
    };
    match Self::parse(&text) {
      Ok(config) => (config, None),
      Err(err) => (Self::salvage(&text), Some(err)),
    }
  }

  /// What in the file was ignored, such as an unknown tool, for the person.
  #[must_use]
  pub fn warnings(&self) -> &[String] {
    &self.warnings
  }

  /// The tools, in the order they run.
  #[must_use]
  pub fn tools(&self) -> &[Box<dyn tools::Tool>] {
    &self.tools
  }

  /// The reason of the first `[[deny]]` entry matching `command`.
  #[must_use]
  pub fn deny_reason(&self, command: &str) -> Option<&str> {
    self
      .deny
      .iter()
      .find(|deny| deny.pattern.is_match(command))
      .map(|deny| deny.reason.as_str())
  }
}

/// Reads the config file at `path`; a missing file reads as empty.
fn read(path: &path::Path) -> Result<String, Error> {
  match fs::read_to_string(path) {
    Ok(text) => Ok(text),
    Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
    Err(source) => Err(Error::Read {
      path: path.to_owned(),
      source,
    }),
  }
}

/// The adapters `tools` turns on, in a fixed order: formatters before the
/// checkers of the same files.
fn build_tools(configured: raw::Tools) -> Vec<Box<dyn tools::Tool>> {
  let mut list: Vec<Box<dyn tools::Tool>> = Vec::new();
  if let Some(options) = configured.rustfmt.and_then(raw::Toggle::into_options)
  {
    list.push(Box::new(tools::rustfmt::Rustfmt {
      toolchain: options.toolchain,
    }));
  }
  if let Some(options) = configured.clippy.and_then(raw::Toggle::into_options) {
    list.push(Box::new(tools::clippy::Clippy {
      deny_warnings: options.deny_warnings,
    }));
  }
  if let Some(options) = configured.ruff.and_then(raw::Toggle::into_options) {
    list.push(Box::new(tools::ruff::Ruff { fix: options.fix }));
  }
  if configured.ty.unwrap_or(false) {
    list.push(Box::new(tools::ty::Ty));
  }
  if let Some(options) = configured.biome.and_then(raw::Toggle::into_options) {
    list.push(Box::new(tools::biome::Biome { fix: options.fix }));
  }
  if configured.oxlint.unwrap_or(false) {
    list.push(Box::new(tools::oxlint::Oxlint));
  }
  if configured.taplo.unwrap_or(false) {
    list.push(Box::new(tools::taplo::Taplo));
  }
  if configured.tsc.unwrap_or(false) {
    list.push(Box::new(tools::tsc::Tsc));
  }
  if configured.svelte_check.unwrap_or(false) {
    list.push(Box::new(tools::svelte_check::SvelteCheck));
  }
  if configured.schema.unwrap_or(false) {
    let user_agent = format!("{}/{}", crate::NAME, env!("CARGO_PKG_VERSION"));
    list.push(Box::new(tools::schema::Schema::new(
      crate::temp_dir().join("schemas"),
      user_agent,
    )));
  }
  list
}

/// Compiles a `[[command]]`.
fn command_tool(
  raw: raw::RawCommand,
) -> Result<tools::command::Command, Error> {
  if raw.format.is_none() && raw.check.is_none() {
    return Err(Error::Command { files: raw.files });
  }
  let mut builder = globset::GlobSetBuilder::new();
  for glob in &raw.files {
    let compiled = globset::Glob::new(glob).map_err(|source| Error::Glob {
      glob: glob.clone(),
      source,
    })?;
    builder.add(compiled);
  }
  let files = builder.build().map_err(|source| Error::Glob {
    glob: raw.files.join(", "),
    source,
  })?;
  let split = |run: Option<String>| -> Result<Option<Vec<String>>, Error> {
    run
      .map(|run| {
        shlex::split(&run)
          .filter(|words| !words.is_empty())
          .ok_or(Error::Run { run })
      })
      .transpose()
  };
  Ok(tools::command::Command::new(
    files,
    split(raw.format)?,
    split(raw.check)?,
  ))
}

/// Where the config lives: `$XDG_CONFIG_HOME/nudge/nudge.toml`, falling back
/// to `~/.config/nudge/nudge.toml`.
#[must_use]
pub fn path() -> Option<path::PathBuf> {
  let base = env::var_os("XDG_CONFIG_HOME")
    .filter(|dir| !dir.is_empty())
    .map(path::PathBuf::from)
    .or_else(|| env::home_dir().map(|home| home.join(".config")))?;
  Some(base.join(crate::NAME).join("nudge.toml"))
}

/// The config's JSON Schema, for editors.
#[cfg(feature = "schema")]
#[must_use]
pub fn schema() -> serde_json::Value {
  schemars::schema_for!(raw::Raw).to_value()
}
