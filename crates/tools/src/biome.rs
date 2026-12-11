//! biome: formats and lints JavaScript, TypeScript, JSON, CSS, Markdown and
//! YAML.
//!
//! biome's Markdown support doesn't know YAML frontmatter and mangles it
//! (a `---` block becomes prose or a heading), so `frontmatter` isolates
//! Markdown files starting with frontmatter to format body-only via stdin,
//! never fix in place, and drop lint diagnostics inside frontmatter lines.

mod frontmatter;

use std::path;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// The extensions biome handles.
const EXTENSIONS: [&str; 14] = [
  "js", "mjs", "cjs", "ts", "mts", "cts", "jsx", "tsx", "json", "jsonc", "css",
  "md", "yaml", "yml",
];

/// Flags that keep biome quiet about files it skips.
const QUIET: [&str; 2] =
  ["--no-errors-on-unmatched", "--files-ignore-unknown=true"];

/// biome's formatter and linter.
#[derive(Debug)]
pub struct Biome {
  /// Run `biome lint --write`: apply safe fixes, report the rest.
  pub fix: bool,
}

impl Tool for Biome {
  fn name(&self) -> &'static str {
    "biome"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &EXTENSIONS)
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
    let fronted: Vec<(&path::PathBuf, usize)> = files
      .iter()
      .filter_map(|file| {
        Some((file, frontmatter::line_count(&root.join(file))?))
      })
      .collect();
    let plain: Vec<&path::PathBuf> = files
      .iter()
      .filter(|file| !fronted.iter().any(|(fronted, _)| fronted == file))
      .collect();
    if action == Action::Format {
      return format_all(root, &plain, &fronted);
    }
    check_all(root, self.fix, &plain, &fronted)
  }
}

/// Formats plain files in one batch, then formats frontmatter Markdown files
/// body-only via stdin.
fn format_all(
  root: &path::Path,
  plain: &[&path::PathBuf],
  fronted: &[(&path::PathBuf, usize)],
) -> Outcome {
  let mut outcomes = Vec::new();
  if !plain.is_empty() {
    let mut command = resolve::command(root, "biome", resolve::Pin::Node);
    command.args(["format", "--write"]).args(QUIET).args(plain);
    outcomes.push(resolve::run_for_exit(command));
  }
  for (file, _) in fronted {
    outcomes.push(frontmatter::format_body(root, file));
  }
  let mut failures = Vec::new();
  for outcome in outcomes {
    match outcome {
      Outcome::Missing => return Outcome::Missing,
      Outcome::Failed(text) => failures.push(text),
      _ => {}
    }
  }
  if failures.is_empty() {
    Outcome::Clean
  } else {
    Outcome::Failed(failures.join("\n"))
  }
}

/// Lints plain files (with optional `--write`) and frontmatter Markdown files
/// (always check-only), dropping diagnostics inside YAML frontmatter.
fn check_all(
  root: &path::Path,
  fix: bool,
  plain: &[&path::PathBuf],
  fronted: &[(&path::PathBuf, usize)],
) -> Outcome {
  let mut found = Vec::new();
  let mut failures = Vec::new();
  let fronted_files: Vec<&path::PathBuf> =
    fronted.iter().map(|(file, _)| *file).collect();
  for (batch, apply_fix) in [(plain.to_vec(), fix), (fronted_files, false)] {
    if batch.is_empty() {
      continue;
    }
    let mut command = resolve::command(root, "biome", resolve::Pin::Node);
    command.args(["lint", "--reporter=github"]).args(QUIET);
    if apply_fix {
      command.arg("--write");
    }
    command.args(&batch);
    let output = match resolve::run(command) {
      Ok(output) => output,
      Err(outcome) => return outcome,
    };
    let mut batch_found = parse(&output.stdout, root);
    if batch_found.is_empty() && !output.success {
      failures.push(output.text());
    }
    found.append(&mut batch_found);
  }
  found.retain(|diagnostic| {
    fronted.iter().all(|(file, lines)| {
      *file != &diagnostic.file
        || diagnostic.line.is_none_or(|line| line as usize > *lines)
    })
  });
  if !found.is_empty() {
    Outcome::Found(found)
  } else if !failures.is_empty() {
    Outcome::Failed(failures.join("\n"))
  } else {
    Outcome::Clean
  }
}

/// Reads GitHub workflow annotations, keeping errors:
/// `::error title=<rule>,file=<path>,line=<n>,col=<n>,...::<message>`.
fn parse(stdout: &str, root: &path::Path) -> Vec<diagnostic::Diagnostic> {
  stdout
    .lines()
    .filter_map(|line| {
      let rest = line.strip_prefix("::error ")?;
      let (fields, message) = rest.split_once("::")?;
      let mut diagnostic = diagnostic::Diagnostic {
        file: path::PathBuf::new(),
        line: None,
        column: None,
        rule: None,
        message: unescape(message),
      };
      for field in fields.split(',') {
        match field.split_once('=') {
          Some(("title", value)) => diagnostic.rule = Some(unescape(value)),
          Some(("file", value)) => {
            diagnostic.file =
              diagnostic::relative(path::Path::new(&unescape(value)), root);
          }
          Some(("line", value)) => diagnostic.line = value.parse().ok(),
          Some(("col", value)) => diagnostic.column = value.parse().ok(),
          _ => {}
        }
      }
      Some(diagnostic)
    })
    .collect()
}

/// Undoes the annotation format's percent-escapes.
fn unescape(text: &str) -> String {
  text
    .replace("%0A", " ")
    .replace("%0D", "")
    .replace("%3A", ":")
    .replace("%2C", ",")
    .replace("%25", "%")
}
