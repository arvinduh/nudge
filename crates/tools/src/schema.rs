//! A built-in schema check for JSON, JSONC, YAML and TOML files.
//!
//! A file's schema is found the way VS Code finds one, first match wins:
//! an in-file pointer (`"$schema"` in JSON, `# yaml-language-server:
//! $schema=<url>` in YAML, `#:schema <url>` in TOML), then the SchemaStore
//! catalog by file name. A file with neither is skipped silently. The
//! catalog and each schema are cached on disk for a week; a download that
//! fails falls back to a stale copy, and with none the file is skipped with
//! a reason for the person.
//!
//! A valid file whose keys or values a schema marks `"deprecated": true`
//! gets a warning for the person, never a block, as an editor's strikethrough.

mod catalog;
mod fetch;
mod format;

use std::fs;
use std::path;

use jsonschema;
use serde_json;

use crate::Action;
use crate::Outcome;
use crate::Tool;
use crate::diagnostic;

/// The rule name schema diagnostics carry.
const RULE: &str = "schema";

/// The schema check.
pub struct Schema {
  /// Downloads, through the cache.
  fetcher: fetch::Fetcher,
}

impl Schema {
  /// A schema check that caches downloads in `cache` and sends `user_agent`
  /// on HTTP requests.
  #[must_use]
  pub fn new(cache: path::PathBuf, user_agent: String) -> Self {
    Self {
      fetcher: fetch::Fetcher { cache, user_agent },
    }
  }

  /// Checks one file, adding what it finds to `found`, and why it couldn't
  /// check or what it uses that is deprecated to `notes`.
  fn check(
    &self,
    root: &path::Path,
    file: &path::Path,
    catalog: &mut Option<Result<catalog::Catalog, String>>,
    found: &mut Vec<diagnostic::Diagnostic>,
    notes: &mut Vec<String>,
  ) {
    let absolute = root.join(file);
    let (Some(fmt), Ok(text)) =
      (format::Format::of(file), fs::read_to_string(&absolute))
    else {
      return;
    };
    let problem = |message: String| diagnostic::Diagnostic {
      file: file.to_owned(),
      line: None,
      column: None,
      rule: Some(RULE.to_owned()),
      message,
    };
    let value = match fmt.parse(&text) {
      Ok(value) => value,
      Err(err) => {
        found.push(problem(format!("cannot parse: {err}")));
        return;
      }
    };
    let url = if let Some(pointer) = fmt.pointer(&text, &value) {
      format::resolve_url(&pointer, &absolute)
    } else {
      let catalog = catalog.get_or_insert_with(|| {
        catalog::Catalog::load(&self.fetcher.json(catalog::CATALOG_URL)?)
      });
      match catalog {
        Ok(catalog) => match catalog.lookup(&absolute) {
          Some(url) => url.to_owned(),
          None => return,
        },
        Err(err) => {
          notes.push(format!("schema catalog unavailable: {err}"));
          return;
        }
      }
    };
    let validator = self.fetcher.json(&url).and_then(|schema| {
      jsonschema::options()
        .with_retriever(self.fetcher.clone())
        .build(&schema)
        .map_err(|err| err.to_string())
    });
    let validator = match validator {
      Ok(validator) => validator,
      Err(err) => {
        notes.push(format!("{}: schema {url} unusable: {err}", file.display()));
        return;
      }
    };
    let before = found.len();
    for error in validator.iter_errors(&value) {
      let at = error.instance_path().to_string();
      let at = if at.is_empty() { "/".to_owned() } else { at };
      found.push(problem(format!("{at}: {error}")));
    }
    // Deprecations are worth a look only once the file is valid.
    if found.len() == before {
      notes.extend(deprecated(&validator, &value, file));
    }
  }
}

/// One line per place in `value` that `validator`'s schema marks deprecated,
/// with the schema's `deprecationMessage` when it has one.
fn deprecated(
  validator: &jsonschema::Validator,
  value: &serde_json::Value,
  file: &path::Path,
) -> Vec<String> {
  let mut lines: Vec<String> = validator
    .evaluate(value)
    .iter_annotations()
    .filter_map(|entry| {
      let annotations = entry.annotations.value();
      if annotations.get("deprecated") != Some(&serde_json::Value::Bool(true)) {
        return None;
      }
      let at = entry.instance_location.as_str();
      let at = at.strip_prefix('/').unwrap_or(at).replace('/', ".");
      let why = annotations
        .get("deprecationMessage")
        .and_then(serde_json::Value::as_str)
        .map_or_default(|why| format!(": {why}"));
      Some(format!("{}: `{at}` is deprecated{why}", file.display()))
    })
    .collect();
  lines.dedup();
  lines
}

impl Tool for Schema {
  fn name(&self) -> &'static str {
    RULE
  }

  fn handles(&self, file: &path::Path) -> bool {
    format::Format::of(file).is_some()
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
    let mut catalog = None;
    let mut found = Vec::new();
    let mut notes = Vec::new();
    for file in files {
      self.check(root, file, &mut catalog, &mut found, &mut notes);
    }
    notes.dedup();
    // An outcome is one kind, so notes wait until the errors are fixed.
    if !found.is_empty() {
      Outcome::Found(found)
    } else if !notes.is_empty() {
      Outcome::Skipped(notes.join("\n"))
    } else {
      Outcome::Clean
    }
  }
}
