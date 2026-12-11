//! Tool adapters: each supported formatter, linter or checker behind one
//! shape.
//!
//! An adapter knows its tool's file types, flags, scope and machine-readable
//! output, and returns an `Outcome` whatever the tool: diagnostics, a
//! failure it could not parse, or "not installed". Paths in and out are
//! relative to the project root the tool runs from. Nothing here knows about
//! agents or hooks.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod biome;
pub mod clippy;
pub mod command;
pub mod diagnostic;
pub mod oxlint;
mod resolve;
pub mod ruff;
pub mod rustfmt;
#[cfg(feature = "schema")]
pub mod schema;
pub mod svelte_check;
pub mod taplo;
pub mod tsc;
pub mod ty;

use std::path;

/// What a tool is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
  /// Rewrite files in place.
  Format,
  /// Report lint, type or schema problems.
  Check,
}

/// How a run went.
#[derive(Debug)]
pub enum Outcome {
  /// Nothing to report.
  Clean,
  /// The tool reported these problems.
  Found(Vec<diagnostic::Diagnostic>),
  /// The tool exited non-zero with output that isn't diagnostics.
  Failed(String),
  /// The tool's binary is not installed.
  Missing,
  /// The tool could not check everything, for this reason; not the agent's
  /// problem, such as a schema that could not be downloaded.
  Skipped(String),
}

/// A formatter, linter or checker.
pub trait Tool {
  /// The tool's name, for messages.
  fn name(&self) -> &str;

  /// Whether the tool handles `file`, a path relative to the project root.
  fn handles(&self, file: &path::Path) -> bool;

  /// What the tool can do.
  fn actions(&self) -> &[Action];

  /// Runs `action` from `root` on `files`, paths relative to `root` that
  /// the tool handles. A tool that checks a whole project reports only
  /// problems in `files`.
  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome;
}

/// Whether `file`'s extension is one of `extensions`.
fn has_extension(file: &path::Path, extensions: &[&str]) -> bool {
  file
    .extension()
    .and_then(|ext| ext.to_str())
    .is_some_and(|ext| extensions.contains(&ext))
}
