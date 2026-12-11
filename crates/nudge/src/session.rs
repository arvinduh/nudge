//! The files a session has edited, kept between its hook calls.
//!
//! Each edit hook appends to a list in the system temp folder, named by
//! the harness's session id, and the stop hook checks that list and clears
//! it once the agent may stop. This is what makes the stop check cover
//! exactly what the agent touched, with no git involved. Edits made through
//! shell commands are not seen.

use std::collections;
use std::fs;
use std::io;
use std::io::Write;
use std::path;

/// One session's list of edited files.
pub struct Log {
  /// The list's file.
  path: path::PathBuf,
}

impl Log {
  /// The list for `session`, or `None` when the id is empty.
  #[must_use]
  pub fn new(session: &str) -> Option<Self> {
    let name: String = session
      .chars()
      .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
      .collect();
    (!name.is_empty()).then(|| Self {
      path: crate::temp_dir().join("sessions").join(name),
    })
  }

  /// True when an edit list file exists for this session.
  #[must_use]
  pub fn exists(&self) -> bool {
    self.path.is_file()
  }

  /// Adds `files` to the list.
  ///
  /// # Errors
  ///
  /// Returns why the temp folder or list could not be written.
  pub fn record(&self, files: &[path::PathBuf]) -> io::Result<()> {
    if let Some(dir) = self.path.parent() {
      fs::create_dir_all(dir)?;
    }
    let mut list = fs::OpenOptions::new()
      .create(true)
      .append(true)
      .open(&self.path)?;
    for file in files {
      writeln!(list, "{}", file.display())?;
    }
    Ok(())
  }

  /// The listed files that still exist, each once.
  #[must_use]
  pub fn files(&self) -> Vec<path::PathBuf> {
    let text = fs::read_to_string(&self.path).unwrap_or_default();
    let unique: collections::BTreeSet<path::PathBuf> = text
      .lines()
      .map(path::PathBuf::from)
      .filter(|file| file.is_file())
      .collect();
    unique.into_iter().collect()
  }

  /// Empties the list. A list that is already gone is fine.
  pub fn clear(&self) {
    // Nothing to do when this fails: the worst case is a re-check.
    let _ = fs::remove_file(&self.path);
  }
}
