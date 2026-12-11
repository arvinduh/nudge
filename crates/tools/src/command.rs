//! A command from the config, for any tool without an adapter.

use std::path;

use globset;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::resolve;

/// The word in a command that becomes the file paths.
pub const FILES: &str = "{files}";

/// A user-defined formatter and/or checker.
pub struct Command {
  /// The name for messages: the first command's program.
  name: String,
  /// The files it handles, matched against paths from the project root.
  files: globset::GlobSet,
  /// The format command, split into words.
  format: Option<Vec<String>>,
  /// The check command, split into words.
  check: Option<Vec<String>>,
  /// The actions it has a command for.
  actions: Vec<Action>,
}

impl Command {
  /// A command for `files` that runs `format` and `check`, each already
  /// split into words with `{files}` where the paths go. Without `{files}`
  /// a command runs once per project.
  #[must_use]
  pub fn new(
    files: globset::GlobSet,
    format: Option<Vec<String>>,
    check: Option<Vec<String>>,
  ) -> Self {
    let name = format
      .iter()
      .chain(check.iter())
      .find_map(|argv| argv.first())
      .cloned()
      .unwrap_or_default();
    let mut actions = Vec::new();
    if format.is_some() {
      actions.push(Action::Format);
    }
    if check.is_some() {
      actions.push(Action::Check);
    }
    Self {
      name,
      files,
      format,
      check,
      actions,
    }
  }
}

impl Tool for Command {
  fn name(&self) -> &str {
    &self.name
  }

  fn handles(&self, file: &path::Path) -> bool {
    self.files.is_match(file)
  }

  fn actions(&self) -> &[Action] {
    &self.actions
  }

  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome {
    let words = match action {
      Action::Format => &self.format,
      Action::Check => &self.check,
    };
    let Some((program, args)) =
      words.as_deref().and_then(<[String]>::split_first)
    else {
      return Outcome::Clean;
    };
    let mut command = resolve::command(root, program, resolve::Pin::None);
    for arg in args {
      if arg == FILES {
        command.args(files);
      } else {
        command.arg(arg);
      }
    }
    resolve::run_for_exit(command)
  }
}
