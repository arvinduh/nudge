//! rustfmt: formats Rust files.

use std::path;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::resolve;

/// rustfmt, through rustup's proxy when a toolchain is named.
pub struct Rustfmt {
  /// The rustup toolchain, such as `nightly`, for `rustfmt +<toolchain>`.
  pub toolchain: Option<String>,
}

impl Tool for Rustfmt {
  fn name(&self) -> &'static str {
    "rustfmt"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["rs"])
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
    let mut command = resolve::command(root, "rustfmt", resolve::Pin::None);
    if let Some(toolchain) = &self.toolchain {
      command.arg(format!("+{toolchain}"));
    }
    command.args(files);
    resolve::run_for_exit(command)
  }
}
