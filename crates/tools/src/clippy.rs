//! clippy: lints Rust projects.

use std::collections;
use std::path;

use serde;
use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// `cargo clippy` over each Cargo workspace that holds an edited file.
#[derive(Debug)]
pub struct Clippy {
  /// Pass `-D warnings`, so warnings count as problems too.
  pub deny_warnings: bool,
}

impl Tool for Clippy {
  fn name(&self) -> &'static str {
    "clippy"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["rs"])
  }

  fn actions(&self) -> &'static [Action] {
    &[Action::Check]
  }

  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome {
    if action != Action::Check {
      return Outcome::Clean;
    }
    let mut found = Vec::new();
    for dir in workspaces(root, files) {
      let mut command = resolve::command(&dir, "cargo", resolve::Pin::None);
      command.args([
        "clippy",
        "--all-targets",
        "--quiet",
        "--message-format=json",
      ]);
      if self.deny_warnings {
        command.args(["--", "-D", "warnings"]);
      }
      let output = match resolve::run(command) {
        Ok(output) => output,
        Err(outcome) => return outcome,
      };
      if output.stderr.contains("no such command: `clippy`") {
        return Outcome::Missing;
      }
      let prefix = dir.strip_prefix(root).unwrap_or(&dir);
      let mut messages = parse(&output.stdout, prefix);
      if messages.is_empty() && !output.success {
        return Outcome::Failed(output.text());
      }
      found.append(&mut messages);
    }
    let found = diagnostic::keep(found, files);
    if found.is_empty() {
      Outcome::Clean
    } else {
      Outcome::Found(found)
    }
  }
}

/// The folders to run cargo from: for each file, the highest folder at or
/// below `root` that holds a `Cargo.toml`. Standalone `.rs` files outside any
/// Cargo package produce an empty set and are skipped cleanly.
fn workspaces(
  root: &path::Path,
  files: &[path::PathBuf],
) -> collections::BTreeSet<path::PathBuf> {
  files
    .iter()
    .filter_map(|file| {
      root
        .join(file)
        .ancestors()
        .skip(1)
        .take_while(|dir| dir.starts_with(root))
        .filter(|dir| dir.join("Cargo.toml").is_file())
        .last()
        .map(path::Path::to_owned)
    })
    .collect()
}

/// One JSON line emitted by `cargo clippy --message-format=json`.
#[derive(serde::Deserialize)]
struct CargoLine {
  /// Message kind (for example `"compiler-message"`).
  reason: String,
  /// Compiler diagnostic payload, present for `"compiler-message"`.
  message: Option<CompilerMessage>,
}

/// Inner compiler diagnostic payload inside a [`CargoLine`].
#[derive(serde::Deserialize)]
struct CompilerMessage {
  /// Severity (`"error"`, `"warning"`, `"note"`, `"help"`).
  level: String,
  /// Primary diagnostic message.
  message: String,
  /// Optional lint or compiler error code.
  code: Option<MessageCode>,
  /// Source spans attached to this diagnostic.
  #[serde(default)]
  spans: Vec<MessageSpan>,
}

/// Lint/error code metadata inside a [`CompilerMessage`].
#[derive(serde::Deserialize)]
struct MessageCode {
  /// Machine-readable lint or compiler code (e.g. `"clippy::unwrap_used"`).
  code: Option<String>,
}

/// Source span inside a [`CompilerMessage`].
#[derive(serde::Deserialize)]
struct MessageSpan {
  /// Path relative to the Cargo workspace root.
  file_name: String,
  /// 1-based start line.
  line_start: Option<u32>,
  /// 1-based start column.
  column_start: Option<u32>,
  /// True on the primary diagnostic span.
  #[serde(default)]
  is_primary: bool,
}

/// Reads cargo's JSON messages: errors and warnings with a primary span,
/// with paths made relative to the project root through `prefix`.
fn parse(stdout: &str, prefix: &path::Path) -> Vec<diagnostic::Diagnostic> {
  stdout
    .lines()
    .filter_map(|line| serde_json::from_str::<CargoLine>(line).ok())
    .filter(|line| line.reason == "compiler-message")
    .filter_map(|line| {
      let message = line.message?;
      if !matches!(message.level.as_str(), "error" | "warning") {
        return None;
      }
      let span = message.spans.into_iter().find(|span| span.is_primary)?;
      Some(diagnostic::Diagnostic {
        file: prefix.join(span.file_name),
        line: span.line_start,
        column: span.column_start,
        rule: message.code.and_then(|code| code.code),
        message: message.message,
      })
    })
    .collect()
}
