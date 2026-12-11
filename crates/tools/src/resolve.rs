//! Which binary runs, and running it.
//!
//! A project's pinned copy wins over `PATH`: `.venv/bin` for Python tools,
//! `node_modules/.bin` for Node tools. The binary runs directly, never
//! through `uv run` or `pnpm exec`, to skip their startup.

use std::io;
use std::path;
use std::process;
use std::thread;

use crate::Outcome;
use crate::diagnostic;

/// Where a project pins its copy of a tool.
#[derive(Clone, Copy)]
pub enum Pin {
  /// Only `PATH`.
  None,
  /// A uv project's `.venv/bin`.
  Python,
  /// A Node project's `node_modules/.bin`.
  Node,
}

/// A command for `program` that runs from `root`, preferring the copy
/// pinned there.
#[must_use]
pub fn command(root: &path::Path, program: &str, pin: Pin) -> process::Command {
  let pinned = match pin {
    Pin::None => None,
    Pin::Python => Some(root.join(".venv").join("bin").join(program)),
    Pin::Node => Some(root.join("node_modules").join(".bin").join(program)),
  };
  let mut command = match pinned.filter(|path| path.is_file()) {
    Some(path) => process::Command::new(path),
    None => process::Command::new(program),
  };
  command.current_dir(root).stdin(process::Stdio::null());
  command
}

/// What a finished command printed and how it exited.
pub struct Output {
  /// Whether it exited 0.
  pub success: bool,
  /// Its stdout.
  pub stdout: String,
  /// Its stderr.
  pub stderr: String,
}

impl Output {
  /// Stdout and stderr together, trimmed.
  #[must_use]
  pub fn text(&self) -> String {
    let mut text = self.stdout.trim().to_owned();
    let stderr = self.stderr.trim();
    if !text.is_empty() && !stderr.is_empty() {
      text.push('\n');
    }
    text.push_str(stderr);
    text
  }

  /// `Clean` on exit 0, otherwise `Failed` with what it printed.
  #[must_use]
  pub fn exit_status(&self) -> Outcome {
    if self.success {
      Outcome::Clean
    } else {
      Outcome::Failed(self.text())
    }
  }
}

/// Runs `command` to completion.
///
/// # Errors
///
/// Returns `Outcome::Missing` when the program isn't installed, or
/// `Outcome::Failed` when it could not start.
pub fn run(mut command: process::Command) -> Result<Output, Outcome> {
  match command.output() {
    Ok(output) => Ok(Output {
      success: output.status.success(),
      stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
      stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }),
    Err(err) if err.kind() == io::ErrorKind::NotFound => Err(Outcome::Missing),
    Err(err) => Err(Outcome::Failed(err.to_string())),
  }
}

/// Runs `command` and reports only how it exited, as formatters do.
#[must_use]
pub fn run_for_exit(command: process::Command) -> Outcome {
  match run(command) {
    Ok(output) => output.exit_status(),
    Err(outcome) => outcome,
  }
}

/// Runs `command`, parses diagnostics with `parse`, and keeps only those
/// affecting `files` when provided.
///
/// If `parse` returns `None`, the tool failed without structured diagnostics.
/// If `parse` succeeds with diagnostics only outside `files`, returns
/// `Outcome::Clean`.
#[must_use]
pub fn run_check(
  command: process::Command,
  files: Option<&[path::PathBuf]>,
  parse: impl FnOnce(&Output) -> Option<Vec<diagnostic::Diagnostic>>,
) -> Outcome {
  let output = match run(command) {
    Ok(output) => output,
    Err(outcome) => return outcome,
  };
  let Some(found) = parse(&output) else {
    return Outcome::Failed(output.text());
  };
  if found.is_empty() {
    return output.exit_status();
  }
  let found = match files {
    Some(files) => diagnostic::keep(found, files),
    None => found,
  };
  if found.is_empty() {
    Outcome::Clean
  } else {
    Outcome::Found(found)
  }
}

/// Runs `command` with `input` on its stdin.
///
/// Stdin is written on its own thread while stdout and stderr drain, so an
/// input larger than the pipe buffer can't deadlock against a tool that
/// streams its output before reading all of its input.
///
/// # Errors
///
/// As `run`, plus `Outcome::Failed` when stdin could not be written.
pub fn run_with_input(
  mut command: process::Command,
  input: &str,
) -> Result<Output, Outcome> {
  command
    .stdin(process::Stdio::piped())
    .stdout(process::Stdio::piped())
    .stderr(process::Stdio::piped());
  let mut child = match command.spawn() {
    Ok(child) => child,
    Err(err) if err.kind() == io::ErrorKind::NotFound => {
      return Err(Outcome::Missing);
    }
    Err(err) => return Err(Outcome::Failed(err.to_string())),
  };
  let stdin = child.stdin.take();
  let (written, output) = thread::scope(|scope| {
    let writer = scope.spawn(|| match stdin {
      Some(mut stdin) => io::Write::write_all(&mut stdin, input.as_bytes()),
      None => Ok(()),
    });
    let output = child.wait_with_output();
    (writer.join(), output)
  });
  let output = output.map_err(|err| Outcome::Failed(err.to_string()))?;
  match written {
    // A tool that exits before reading all of stdin reports why itself.
    Ok(Ok(())) => {}
    Ok(Err(err)) if err.kind() == io::ErrorKind::BrokenPipe => {}
    Ok(Err(err)) => return Err(Outcome::Failed(err.to_string())),
    Err(_) => return Err(Outcome::Failed("stdin writer panicked".to_owned())),
  }
  Ok(Output {
    success: output.status.success(),
    stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
    stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
  })
}
