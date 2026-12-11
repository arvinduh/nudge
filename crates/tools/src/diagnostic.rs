//! One problem a tool reported, whatever the tool.

use std::collections;
use std::fmt;
use std::path;

/// A problem in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
  /// The file, relative to the project root.
  pub file: path::PathBuf,
  /// The 1-based line, when the tool gave one.
  pub line: Option<u32>,
  /// The 1-based column, when the tool gave one.
  pub column: Option<u32>,
  /// The tool's rule or code, such as `clippy::unwrap_used`.
  pub rule: Option<String>,
  /// What is wrong.
  pub message: String,
}

impl fmt::Display for Diagnostic {
  /// `path:line:col rule: message`, leaving out what the tool didn't give.
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.file.display())?;
    if let Some(line) = self.line {
      write!(f, ":{line}")?;
      if let Some(column) = self.column {
        write!(f, ":{column}")?;
      }
    }
    if let Some(rule) = &self.rule {
      write!(f, " {rule}")?;
    }
    write!(f, ": {}", self.message)
  }
}

/// `path` relative to `root`, without a leading `./`.
#[must_use]
pub fn relative(path: &path::Path, root: &path::Path) -> path::PathBuf {
  let path = path.strip_prefix(root).unwrap_or(path);
  path.strip_prefix(".").unwrap_or(path).to_owned()
}

/// Keeps only diagnostics in `files`, each once, so a project-wide tool
/// never reports old problems elsewhere, nor one problem per build target.
#[must_use]
pub fn keep(
  diagnostics: Vec<Diagnostic>,
  files: &[path::PathBuf],
) -> Vec<Diagnostic> {
  let wanted: collections::HashSet<&path::Path> =
    files.iter().map(path::PathBuf::as_path).collect();
  let mut seen = collections::HashSet::new();
  diagnostics
    .into_iter()
    .filter(|diagnostic| wanted.contains(diagnostic.file.as_path()))
    .filter(|diagnostic| seen.insert(diagnostic.to_string()))
    .collect()
}
