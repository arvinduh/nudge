//! Runs the configured tools on a set of files, grouped by project.

use std::collections;
use std::path;

use tools;
use tools::diagnostic;

use crate::config;
use crate::project;

/// Output lines kept in a summary, so a big backlog can't flood the agent.
const MAX_LINES: usize = 30;

/// Characters kept per line, since some messages quote whole values.
const MAX_WIDTH: usize = 200;

/// What one run of the tools found.
#[derive(Default)]
pub struct Report {
  /// Diagnostics, each with its project root.
  found: Vec<(path::PathBuf, diagnostic::Diagnostic)>,
  /// Tools that failed without diagnostics, with what they printed.
  failed: Vec<(String, String)>,
  /// Tools that aren't installed.
  missing: collections::BTreeSet<String>,
  /// Why some files went unchecked.
  skipped: Vec<String>,
}

impl Report {
  /// Whether a tool found problems or failed: something for the agent.
  #[must_use]
  pub fn has_problems(&self) -> bool {
    !self.found.is_empty() || !self.failed.is_empty()
  }

  /// Whether a tool was missing or skipped files: something for the person.
  #[must_use]
  pub fn has_warnings(&self) -> bool {
    !self.missing.is_empty() || !self.skipped.is_empty()
  }

  /// The problems in at most `MAX_LINES` lines, one per diagnostic as
  /// `path:line:col rule: message` with paths relative to `cwd`, then a
  /// count per rule of what didn't fit.
  #[must_use]
  pub fn problems(&self, cwd: &path::Path) -> Option<String> {
    if !self.has_problems() {
      return None;
    }
    let mut text: Vec<String> = Vec::with_capacity(MAX_LINES + 1);
    let mut rest: collections::BTreeMap<&str, usize> =
      collections::BTreeMap::new();
    let mut hidden = 0usize;
    for (root, found) in &self.found {
      let rule = found.rule.as_deref().unwrap_or("other");
      push_line(&mut text, &mut rest, &mut hidden, rule, || {
        let mut shown = found.clone();
        shown.file = diagnostic::relative(&root.join(&found.file), cwd);
        shown.to_string()
      });
    }
    for (tool, output) in &self.failed {
      push_line(&mut text, &mut rest, &mut hidden, tool, || {
        format!("{tool} failed:")
      });
      for line in output.lines() {
        push_line(&mut text, &mut rest, &mut hidden, "output", || {
          format!("  {line}")
        });
      }
    }
    if hidden > 0 {
      let counts: Vec<String> = rest
        .iter()
        .map(|(rule, count)| format!("{rule} {count}"))
        .collect();
      text.push(format!("... {hidden} more: {}", counts.join(", ")));
    }
    Some(text.join("\n"))
  }

  /// Missing tools and skipped files, for the person.
  #[must_use]
  pub fn warnings(&self) -> Option<String> {
    let mut lines = Vec::new();
    if !self.missing.is_empty() {
      let names: Vec<&str> = self.missing.iter().map(String::as_str).collect();
      lines.push(format!("not installed: {}", names.join(", ")));
    }
    lines.extend(self.skipped.iter().cloned());
    (!lines.is_empty()).then(|| lines.join("\n"))
  }
}

/// Runs every configured tool that can do `action` on the `files` it
/// handles, once per project.
///
/// Files are grouped by `project::root`, with relative paths resolved
/// against `cwd`, and each tool runs from the root so it finds the
/// project's own config.
///
/// # Side Effects
///
/// Formatters rewrite the files, and linters may apply fixes.
#[must_use]
pub fn run(
  config: &config::Config,
  action: tools::Action,
  files: &[path::PathBuf],
  cwd: &path::Path,
) -> Report {
  let mut report = Report::default();
  for (root, files) in project::group(files, cwd) {
    for tool in config.tools() {
      if !tool.actions().contains(&action) {
        continue;
      }
      let matched: Vec<path::PathBuf> = files
        .iter()
        .filter(|file| tool.handles(file))
        .cloned()
        .collect();
      if matched.is_empty() {
        continue;
      }
      match tool.run(action, &root, &matched) {
        tools::Outcome::Clean => {}
        tools::Outcome::Found(found) => report
          .found
          .extend(found.into_iter().map(|found| (root.clone(), found))),
        tools::Outcome::Failed(output) => {
          report.failed.push((tool.name().to_owned(), output));
        }
        tools::Outcome::Missing => {
          report.missing.insert(tool.name().to_owned());
        }
        tools::Outcome::Skipped(why) => report.skipped.push(why),
      }
    }
  }
  report
}

/// Appends `line()` up to `MAX_LINES`, counting overflow entries by `rule`.
fn push_line<'a>(
  text: &mut Vec<String>,
  rest: &mut collections::BTreeMap<&'a str, usize>,
  hidden: &mut usize,
  rule: &'a str,
  line: impl FnOnce() -> String,
) {
  if text.len() < MAX_LINES {
    text.push(shorten(&line()));
  } else {
    *hidden += 1;
    *rest.entry(rule).or_default() += 1;
  }
}

/// `line` cut to `MAX_WIDTH` characters.
fn shorten(line: &str) -> String {
  if line.len() <= MAX_WIDTH {
    return line.to_owned();
  }
  match line.char_indices().nth(MAX_WIDTH) {
    Some((end, _)) => format!("{}...", &line[..end]),
    None => line.to_owned(),
  }
}
