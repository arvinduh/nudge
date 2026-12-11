//! taplo: formats TOML files.

use std::path;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::resolve;

/// taplo's formatter.
pub struct Taplo;

impl Tool for Taplo {
  fn name(&self) -> &'static str {
    "taplo"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["toml"])
  }

  fn actions(&self) -> &'static [Action] {
    &[Action::Format]
  }

  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome {
    if action != Action::Format {
      return Outcome::Clean;
    }
    let mut command = resolve::command(root, "taplo", resolve::Pin::None);
    command.arg("fmt").args(files);
    resolve::run_for_exit(command)
  }
}
