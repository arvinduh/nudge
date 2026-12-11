//! YAML frontmatter preservation for Markdown files formatted via biome.

use std::fs;
use std::path;

use crate::Outcome;
use crate::resolve;

/// For a Markdown file that starts with YAML frontmatter, the number of
/// lines the frontmatter and the blank lines after it take.
pub fn line_count(file: &path::Path) -> Option<usize> {
  if !crate::has_extension(file, &["md"]) {
    return None;
  }
  let text = fs::read_to_string(file).ok()?;
  split(&text).map(|(head, _)| head.lines().count())
}

/// Formats the body of a Markdown file with frontmatter through stdin and
/// writes it back behind the untouched frontmatter.
pub fn format_body(root: &path::Path, file: &path::Path) -> Outcome {
  let absolute = root.join(file);
  let Ok(text) = fs::read_to_string(&absolute) else {
    return Outcome::Clean;
  };
  let Some((head, body)) = split(&text) else {
    return Outcome::Clean;
  };
  let mut command = resolve::command(root, "biome", resolve::Pin::Node);
  command
    .arg("format")
    .arg(format!("--stdin-file-path={}", file.display()));
  let output = match resolve::run_with_input(command, body) {
    Ok(output) => output,
    Err(outcome) => return outcome,
  };
  if !output.success {
    return Outcome::Failed(output.text());
  }
  let formatted = format!("{head}{}", output.stdout);
  if formatted != text
    && let Err(err) = fs::write(&absolute, formatted)
  {
    return Outcome::Failed(format!("{}: {err}", file.display()));
  }
  Outcome::Clean
}

/// Splits `text` into its frontmatter (with the blank lines after it) and
/// the body, or `None` when it has no frontmatter.
fn split(text: &str) -> Option<(&str, &str)> {
  let mut offset = 0;
  let mut closed = false;
  for (index, line) in text.split_inclusive('\n').enumerate() {
    let bare = line.trim_end();
    if index == 0 {
      if bare != "---" {
        return None;
      }
    } else if !closed {
      closed = bare == "---" || bare == "...";
    } else if !bare.is_empty() {
      break;
    }
    offset += line.len();
  }
  closed.then(|| text.split_at(offset))
}
