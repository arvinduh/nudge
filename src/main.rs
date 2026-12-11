//! The nudge binary: parses arguments and owns the single stdout/stderr and
//! exit-code boundary. Commands live in `cli`; composable primitives in `nudge`.

#![deny(clippy::print_stdout, clippy::print_stderr)]

mod cli;

use std::process;

use clap::Parser;

fn main() -> process::ExitCode {
  match cli::Args::parse().run() {
    Ok(out) => emit(out),
    Err(err) => emit_error(&err),
  }
}

/// Prints a command's optional stdout/stderr and maps its status to an exit
/// code.
#[expect(
  clippy::print_stdout,
  clippy::print_stderr,
  reason = "single binary output boundary"
)]
fn emit(out: cli::Output) -> process::ExitCode {
  if let Some(stdout) = out.stdout {
    println!("{stdout}");
  }
  if let Some(stderr) = out.stderr {
    eprintln!("{stderr}");
  }
  out.status.into()
}

/// Prints a fatal CLI error to stderr and exits with `Status::Broken`.
#[expect(clippy::print_stderr, reason = "single binary output boundary")]
fn emit_error(err: &cli::Error) -> process::ExitCode {
  eprintln!("{}: {err}", nudge::NAME);
  cli::Status::Broken.into()
}
