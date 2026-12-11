//! nudge's library: config, policy mapping hooks to checks, and the session's
//! edit list.
//!
//! `hooks` (`nudge-hooks`) turns each harness's JSON into neutral events and
//! back; `tools` (`nudge-tools`) runs the tools. This crate exposes composable
//! primitives: `config` loads `nudge.toml`, `check` runs tools on files
//! grouped by `project`, `session` tracks edited paths, and `policy` turns
//! results into hook replies. It never prints; `nudge-cli` owns lifetimes and
//! stdout/stderr.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod check;
pub mod config;
pub mod policy;
pub mod project;
pub mod session;

/// The tool's name: its config folder, temp folder and message prefix. The
/// one place to change on a rename, besides the package names.
pub const NAME: &str = "nudge";

/// The folder in the system temp folder where nudge keeps state.
#[must_use]
pub fn temp_dir() -> std::path::PathBuf {
  std::env::temp_dir().join(NAME)
}
