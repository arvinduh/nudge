//! svelte-check: type-checks Svelte projects.

use std::path;

use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;
use crate::resolve;

/// `svelte-check` over the project, filtered to the edited files.
#[derive(Debug)]
pub struct SvelteCheck;

impl Tool for SvelteCheck {
  fn name(&self) -> &'static str {
    "svelte-check"
  }

  fn handles(&self, file: &path::Path) -> bool {
    crate::has_extension(file, &["svelte"])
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
    let mut command =
      resolve::command(root, "svelte-check", resolve::Pin::Node);
    command.args(["--output", "machine"]);
    resolve::run_check(command, Some(files), |output| {
      Some(
        output
          .stdout
          .lines()
          .filter_map(|line| parse_line(line, root))
          .collect(),
      )
    })
  }
}

/// Reads one error line of `--output machine`:
/// `<time> ERROR "<path>" <line>:<col> "<message>"`.
fn parse_line(line: &str, root: &path::Path) -> Option<diagnostic::Diagnostic> {
  let mut words = line.splitn(3, ' ');
  let _time = words.next()?;
  if words.next()? != "ERROR" {
    return None;
  }
  let (file, rest) = json_string(words.next()?)?;
  let (position, rest) = rest.trim_start().split_once(' ')?;
  let (line, column) = position.split_once(':')?;
  let (message, _) = json_string(rest.trim_start())?;
  Some(diagnostic::Diagnostic {
    file: diagnostic::relative(path::Path::new(&file), root),
    line: line.parse().ok(),
    column: column.parse().ok(),
    rule: None,
    message,
  })
}

/// Splits a leading JSON string off `text`: the decoded string and the rest.
fn json_string(text: &str) -> Option<(String, &str)> {
  let mut stream =
    serde_json::Deserializer::from_str(text).into_iter::<String>();
  let value = stream.next()?.ok()?;
  let end = stream.byte_offset();
  Some((value, &text[end..]))
}
