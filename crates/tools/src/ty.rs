//! ty: type-checks Python files.

use std::path;

use serde;
use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// GitLab severities that ty gives its errors; warnings are `minor`.
const ERRORS: [&str; 3] = ["major", "critical", "blocker"];

/// ty's checker. Given files, it checks them within their project and
/// reports only problems in them.
#[derive(Debug)]
pub struct Ty;

impl Tool for Ty {
  fn name(&self) -> &'static str {
    "ty"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["py", "pyi"])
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
    let mut command = resolve::command(root, "ty", resolve::Pin::Python);
    command
      .args(["check", "--output-format=gitlab"])
      .args(files);
    resolve::run_check(command, Some(files), |output| {
      parse(&output.stdout, root)
    })
  }
}

/// One diagnostic entry from `ty check --output-format=gitlab`.
#[derive(serde::Deserialize)]
struct GitLabDiagnostic {
  /// GitLab Code Quality severity (`"minor"`, `"major"`, `"critical"`, ...).
  #[serde(default)]
  severity: String,
  /// Rule name (for example `"invalid-assignment"`).
  #[serde(default)]
  check_name: String,
  /// Human-readable description (often prefixed with `check_name: `).
  #[serde(default)]
  description: String,
  /// Source location for the diagnostic.
  #[serde(default)]
  location: GitLabLocation,
}

/// Location object inside a [`GitLabDiagnostic`].
#[derive(Default, serde::Deserialize)]
struct GitLabLocation {
  /// Target file path.
  #[serde(default)]
  path: String,
  /// Line + column position range, when emitted.
  positions: Option<GitLabPositions>,
  /// Fallback line-only object, when `positions` is absent.
  lines: Option<GitLabLines>,
}

/// Line and column positions inside a [`GitLabLocation`].
#[derive(serde::Deserialize)]
struct GitLabPositions {
  /// Start line and column.
  begin: Option<GitLabBegin>,
}

/// Start position inside [`GitLabPositions`].
#[derive(serde::Deserialize)]
struct GitLabBegin {
  /// 1-based line number.
  line: Option<u32>,
  /// 1-based column number.
  column: Option<u32>,
}

/// Line-only fallback inside [`GitLabLocation`].
#[derive(serde::Deserialize)]
struct GitLabLines {
  /// 1-based start line.
  begin: Option<u32>,
}

/// Reads ty's GitLab Code Quality JSON, keeping errors only, or `None`
/// when it isn't that.
fn parse(
  stdout: &str,
  root: &path::Path,
) -> Option<Vec<diagnostic::Diagnostic>> {
  let items: Vec<GitLabDiagnostic> = serde_json::from_str(stdout).ok()?;
  let found = items
    .into_iter()
    .filter(|item| ERRORS.contains(&item.severity.as_str()))
    .map(|item| {
      let message = item
        .description
        .strip_prefix(&item.check_name)
        .and_then(|rest| rest.strip_prefix(": "))
        .unwrap_or(&item.description)
        .to_owned();
      let begin = item
        .location
        .positions
        .as_ref()
        .and_then(|pos| pos.begin.as_ref());
      let line = begin
        .and_then(|b| b.line)
        .or_else(|| item.location.lines.as_ref().and_then(|l| l.begin));
      diagnostic::Diagnostic {
        file: diagnostic::relative(path::Path::new(&item.location.path), root),
        line,
        column: begin.and_then(|b| b.column),
        rule: (!item.check_name.is_empty()).then_some(item.check_name),
        message,
      }
    })
    .collect();
  Some(found)
}
