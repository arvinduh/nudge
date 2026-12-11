//! `nudge fmt` and `nudge lint`: the hooks' format and check, run by hand or in
//! CI.

use std::env;
use std::path;

use nudge::check;
use nudge::project;
use tools;

use crate::cli;

/// Arguments for `nudge fmt` and `nudge lint`.
#[derive(clap::Args)]
pub struct CheckArgs {
  /// Files or directories. Directories skip `.git` and what `.gitignore`
  /// excludes. Defaults to the current directory.
  paths: Vec<path::PathBuf>,
}

impl CheckArgs {
  /// Runs `action` and returns formatted problems (stdout), warnings (stderr),
  /// and exit status: `1` when a tool found problems or failed, `2` when the
  /// only trouble is a missing tool or skipped files.
  pub fn run(self, action: tools::Action) -> Result<cli::Output, cli::Error> {
    let config = cli::load_config()?;
    let cwd = env::current_dir()?;
    let paths = if self.paths.is_empty() {
      vec![cwd.clone()]
    } else {
      self.paths
    };
    let report = check::run(&config, action, &project::walk(&paths), &cwd);
    let status = if report.has_problems() {
      cli::Status::Problems
    } else if report.has_warnings() {
      cli::Status::Broken
    } else {
      cli::Status::Clean
    };
    Ok(cli::Output {
      status,
      stdout: report.problems(&cwd),
      stderr: config
        .warnings()
        .iter()
        .cloned()
        .chain(report.warnings())
        .reduce(|all, line| format!("{all}\n{line}"))
        .map(|warnings| format!("{}: {warnings}", nudge::NAME)),
    })
  }
}
