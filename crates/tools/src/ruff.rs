//! ruff: formats and lints Python files.

use std::path;

use serde;
use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// ruff's formatter and linter.
#[derive(Debug)]
pub struct Ruff {
  /// Run `ruff check --fix`: fix what it can, report the rest.
  pub fix: bool,
}

impl Tool for Ruff {
  fn name(&self) -> &'static str {
    "ruff"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["py", "pyi"])
  }

  fn actions(&self) -> &'static [Action] {
    &[Action::Format, Action::Check]
  }

  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome {
    let mut command = resolve::command(root, "ruff", resolve::Pin::Python);
    if action == Action::Format {
      command.arg("format").args(files);
      return resolve::run_for_exit(command);
    }
    command.args(["check", "--output-format=json"]);
    if self.fix {
      command.arg("--fix");
    }
    command.args(files);
    resolve::run_check(command, None, |output| parse(&output.stdout, root))
  }
}

/// One diagnostic entry from `ruff check --output-format=json`.
#[derive(serde::Deserialize)]
struct RuffDiagnostic {
  /// File path reported by ruff.
  #[serde(default)]
  filename: String,
  /// Optional 1-based start location.
  location: Option<RuffLocation>,
  /// Lint rule code (for example `"F401"`).
  code: Option<String>,
  /// Diagnostic message text.
  #[serde(default)]
  message: String,
}

/// Start position inside a [`RuffDiagnostic`].
#[derive(serde::Deserialize)]
struct RuffLocation {
  /// 1-based line number.
  row: Option<u32>,
  /// 1-based column number.
  column: Option<u32>,
}

/// Reads `ruff check --output-format=json`, or `None` when it isn't that.
fn parse(
  stdout: &str,
  root: &path::Path,
) -> Option<Vec<diagnostic::Diagnostic>> {
  let items: Vec<RuffDiagnostic> = serde_json::from_str(stdout).ok()?;
  Some(
    items
      .into_iter()
      .map(|item| diagnostic::Diagnostic {
        file: diagnostic::relative(path::Path::new(&item.filename), root),
        line: item.location.as_ref().and_then(|loc| loc.row),
        column: item.location.as_ref().and_then(|loc| loc.column),
        rule: item.code,
        message: item.message,
      })
      .collect(),
  )
}
