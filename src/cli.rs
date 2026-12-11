//! Command routing, shared CLI output types, and config loading.

mod check;
mod hook;
mod hooks;
mod schema;
mod update;

use std::io;
use std::process;

use clap::builder::styling;
use nudge::config;
use self_update;
use thiserror;
use tools;

/// Cargo-styled colored `--help` palette.
const STYLES: clap::builder::Styles = clap::builder::Styles::styled()
  .header(styling::AnsiColor::Green.on_default().bold())
  .usage(styling::AnsiColor::Green.on_default().bold())
  .literal(styling::AnsiColor::Cyan.on_default().bold())
  .placeholder(styling::AnsiColor::Cyan.on_default());

/// nudge: format, check and deny hooks for coding agents.
#[derive(clap::Parser)]
#[command(version, styles = STYLES)]
pub enum Args {
  /// Answer a harness hook. Reads the hook's JSON on stdin.
  Hook(hook::HookArgs),
  /// Print the settings snippet that registers nudge with a harness.
  Hooks(hooks::HooksArgs),
  /// Format files with the configured tools, as the edit hook does.
  Fmt(check::CheckArgs),
  /// Check files with the configured tools, as the stop hook does.
  Lint(check::CheckArgs),
  /// Replace this binary with the latest release.
  Update(update::UpdateArgs),
  /// Print the config's JSON Schema.
  #[command(hide = true)]
  Schema(schema::SchemaArgs),
}

impl Args {
  /// Runs the chosen command and returns its pending output and exit status.
  pub fn run(self) -> Result<Output, Error> {
    match self {
      Self::Hook(args) => args.run(),
      Self::Hooks(args) => Ok(args.run()),
      Self::Fmt(args) => args.run(tools::Action::Format),
      Self::Lint(args) => args.run(tools::Action::Check),
      Self::Update(args) => args.run(),
      Self::Schema(args) => Ok(args.run()),
    }
  }
}

/// Everything a subcommand emits at the binary boundary.
pub struct Output {
  /// Exit status.
  pub status: Status,
  /// Optional line/payload printed to stdout.
  pub stdout: Option<String>,
  /// Optional diagnostic line printed to stderr.
  pub stderr: Option<String>,
}

impl Output {
  /// A clean result with one stdout payload.
  pub fn stdout(text: impl Into<String>) -> Self {
    Self::maybe_stdout(Some(text.into()))
  }

  /// A clean result printing `stdout` only when `Some`.
  pub fn maybe_stdout(stdout: Option<String>) -> Self {
    Self {
      status: Status::Clean,
      stdout,
      stderr: None,
    }
  }
}

/// A harness, as named on the command line.
#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Harness {
  /// Claude Code.
  Claude,
  /// Antigravity: the agy CLI and the IDE.
  Antigravity,
}

/// How a command ended.
pub enum Status {
  /// Nothing to report.
  Clean,
  /// A check found problems.
  Problems,
  /// nudge could not check everything, such as when a tool is missing.
  Broken,
}

impl From<Status> for process::ExitCode {
  fn from(status: Status) -> Self {
    match status {
      Status::Clean => Self::SUCCESS,
      Status::Problems => Self::from(1),
      Status::Broken => Self::from(2),
    }
  }
}

/// Why a command could not run.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Reading stdin or the working directory failed.
  #[error(transparent)]
  Io(#[from] io::Error),
  /// The config file is invalid.
  #[error(transparent)]
  Config(#[from] config::Error),
  /// Checking for or installing a release failed.
  #[error(transparent)]
  Update(#[from] self_update::errors::Error),
  /// Neither `XDG_CONFIG_HOME` nor `HOME` is set.
  #[error("cannot find the config: neither XDG_CONFIG_HOME nor HOME is set")]
  NoConfigPath,
}

/// Loads the config from its usual place.
fn load_config() -> Result<config::Config, Error> {
  let path = config::path().ok_or(Error::NoConfigPath)?;
  Ok(config::Config::load(&path)?)
}
