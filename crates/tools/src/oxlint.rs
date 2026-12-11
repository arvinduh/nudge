//! oxlint: flags uses of deprecated JS and TS APIs, as an editor's
//! strikethrough does.
//!
//! Runs type-aware with `typescript/no-deprecated` as an error. A project with
//! its own oxlint config keeps every rule it sets; without one, only that rule
//! runs, so oxlint doesn't repeat biome's lint. Type-aware rules need the
//! separate `oxlint-tsgolint` binary; without it the check is skipped, not
//! failed.

use std::path;

use serde;
use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// The extensions oxlint checks here. Its type-aware rules skip `.svelte`,
/// `.vue` and `.astro` script blocks, so those aren't listed.
const EXTENSIONS: [&str; 8] =
  ["js", "mjs", "cjs", "ts", "mts", "cts", "jsx", "tsx"];

/// The config files oxlint finds on its own in the project root.
const CONFIGS: [&str; 3] =
  [".oxlintrc.json", ".oxlintrc.jsonc", "oxlint.config.ts"];

/// The rule nudge always turns on.
const RULE: &str = "typescript/no-deprecated";

/// What oxlint prints when `oxlint-tsgolint` isn't installed.
const NO_TSGOLINT: &str = "Failed to find type-aware linter executable";

/// oxlint's linter, type-aware.
#[derive(Debug)]
pub struct Oxlint;

impl Tool for Oxlint {
  fn name(&self) -> &'static str {
    "oxlint"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &EXTENSIONS)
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
    let mut command = resolve::command(root, "oxlint", resolve::Pin::Node);
    command.args(["--type-aware", "--format=json"]);
    if !CONFIGS.iter().any(|name| root.join(name).is_file()) {
      command.args(["--allow=all"]);
    }
    command.args(["--deny", RULE]).args(files);
    let output = match resolve::run(command) {
      Ok(output) => output,
      Err(outcome) => return outcome,
    };
    if output.text().contains(NO_TSGOLINT) {
      return Outcome::Skipped(
        "oxlint-tsgolint isn't installed, so deprecations weren't checked"
          .to_owned(),
      );
    }
    let Some(found) = parse(&output.stdout, root) else {
      return Outcome::Failed(output.text());
    };
    let found = diagnostic::keep(found, files);
    if found.is_empty() {
      Outcome::Clean
    } else {
      Outcome::Found(found)
    }
  }
}

/// oxlint's `--format=json` report.
#[derive(serde::Deserialize)]
struct Report {
  /// Every problem found.
  diagnostics: Vec<Entry>,
}

/// One problem in a [`Report`].
#[derive(serde::Deserialize)]
struct Entry {
  /// What is wrong.
  message: String,
  /// The rule, such as `typescript(no-deprecated)`.
  #[serde(default)]
  code: Option<String>,
  /// `"error"`, `"warning"` or `"advice"`.
  severity: String,
  /// The file, relative to where oxlint ran.
  filename: String,
  /// Where in the file; the first label is the main one.
  #[serde(default)]
  labels: Vec<Label>,
}

/// A highlighted span in an [`Entry`].
#[derive(serde::Deserialize)]
struct Label {
  /// Its position.
  span: Span,
}

/// The position of a [`Label`].
#[derive(serde::Deserialize)]
struct Span {
  /// 1-based line.
  line: u32,
  /// 1-based column.
  column: u32,
}

/// Reads oxlint's JSON report, keeping errors only, or `None` when it isn't
/// one.
fn parse(
  stdout: &str,
  root: &path::Path,
) -> Option<Vec<diagnostic::Diagnostic>> {
  let report: Report = serde_json::from_str(stdout).ok()?;
  let found = report
    .diagnostics
    .into_iter()
    .filter(|entry| entry.severity == "error")
    .map(|entry| {
      let span = entry.labels.first().map(|label| &label.span);
      diagnostic::Diagnostic {
        file: diagnostic::relative(path::Path::new(&entry.filename), root),
        line: span.map(|span| span.line),
        column: span.map(|span| span.column),
        rule: entry.code,
        message: entry.message,
      }
    })
    .collect();
  Some(found)
}
