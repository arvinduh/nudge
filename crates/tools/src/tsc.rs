//! tsc: type-checks TypeScript projects.
//!
//! Runs `tsc --noEmit` once per `tsconfig.json` that owns an edited file,
//! from that config's folder, and reports only errors in the edited files.
//! Files with no `tsconfig.json` above them are skipped, and so are Svelte
//! projects, which svelte-check owns.

use std::collections;
use std::path;
use std::process;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// The extensions tsc checks here. Plain JS is left to biome and oxlint.
const EXTENSIONS: [&str; 4] = ["ts", "mts", "cts", "tsx"];

/// Files whose presence marks a Svelte project, where svelte-check runs tsc's
/// checks itself.
const SVELTE_CONFIGS: [&str; 4] = [
  "svelte.config.js",
  "svelte.config.mjs",
  "svelte.config.cjs",
  "svelte.config.ts",
];

/// TypeScript's compiler, type-checking only.
#[derive(Debug)]
pub struct Tsc;

impl Tool for Tsc {
  fn name(&self) -> &'static str {
    "tsc"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &EXTENSIONS)
  }

  fn actions(&self) -> &'static [Action] {
    &[Action::Check]
  }

  fn run(
    &self,
    action: Action,
    root: &path::Path,
    files: &[path::PathBuf],
  ) -> Outcome {
    if action != Action::Check {
      return Outcome::Clean;
    }
    let mut found = Vec::new();
    for dir in projects(root, files) {
      let output = match resolve::run(command(&dir)) {
        Ok(output) => output,
        Err(outcome) => return outcome,
      };
      let prefix = dir.strip_prefix(root).unwrap_or(&dir);
      let mut errors = parse(&output.stdout, prefix);
      if errors.is_empty() && !output.success {
        return Outcome::Failed(output.text());
      }
      found.append(&mut errors);
    }
    let found = diagnostic::keep(found, files);
    if found.is_empty() {
      Outcome::Clean
    } else {
      Outcome::Found(found)
    }
  }
}

/// The folders to run tsc from: for each file, the nearest folder at or below
/// `root` holding a `tsconfig.json`, unless that folder is a Svelte project.
fn projects(
  root: &path::Path,
  files: &[path::PathBuf],
) -> collections::BTreeSet<path::PathBuf> {
  files
    .iter()
    .filter_map(|file| {
      root
        .join(file)
        .ancestors()
        .skip(1)
        .take_while(|dir| dir.starts_with(root))
        .find(|dir| dir.join("tsconfig.json").is_file())
        .map(path::Path::to_owned)
    })
    .filter(|dir| !SVELTE_CONFIGS.iter().any(|name| dir.join(name).is_file()))
    .collect()
}

/// `tsc --noEmit` for the project in `dir`. The project's `tsc` wins, then its
/// `tsgo` (TypeScript's native preview), then `tsc` on `PATH`.
fn command(dir: &path::Path) -> process::Command {
  let bin = dir.join("node_modules").join(".bin");
  let program = if !bin.join("tsc").is_file() && bin.join("tsgo").is_file() {
    "tsgo"
  } else {
    "tsc"
  };
  let mut command = resolve::command(dir, program, resolve::Pin::Node);
  command.args(["--noEmit", "--pretty", "false", "-p", "tsconfig.json"]);
  command
}

/// Reads tsc's plain output, `file(line,col): error TS1234: message`, one
/// error per line; indented continuation lines and errors without a file are
/// dropped. Paths are relative to the project folder, so `prefix` makes them
/// relative to the root.
fn parse(stdout: &str, prefix: &path::Path) -> Vec<diagnostic::Diagnostic> {
  stdout
    .lines()
    .filter_map(|line| {
      let (location, rest) = line.split_once("): error ")?;
      let (file, position) = location.rsplit_once('(')?;
      let (row, column) = position.split_once(',')?;
      let (code, message) = rest.split_once(": ")?;
      Some(diagnostic::Diagnostic {
        file: prefix.join(file),
        line: row.parse().ok(),
        column: column.parse().ok(),
        rule: Some(code.to_owned()),
        message: message.to_owned(),
      })
    })
    .collect()
}
