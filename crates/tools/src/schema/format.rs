//! Structured config format detection, parsing, and in-file schema pointers.

use std::path;

use jsonc_parser;
use serde_json;
use serde_yaml_ng;
use toml;

/// The file formats the schema check reads.
#[derive(Clone, Copy)]
pub enum Format {
  /// JSON, read leniently as JSONC.
  Json,
  /// YAML.
  Yaml,
  /// TOML.
  Toml,
}

impl Format {
  /// The format of `file`, by extension.
  pub fn of(file: &path::Path) -> Option<Self> {
    match file.extension()?.to_str()? {
      "json" | "jsonc" => Some(Self::Json),
      "yaml" | "yml" => Some(Self::Yaml),
      "toml" => Some(Self::Toml),
      _ => None,
    }
  }

  /// Parses `text` into a JSON value.
  pub fn parse(self, text: &str) -> Result<serde_json::Value, String> {
    match self {
      Self::Json => jsonc_parser::parse_to_serde_value(
        text,
        &jsonc_parser::ParseOptions::default(),
      )
      .map_err(|err| err.to_string()),
      Self::Yaml => {
        serde_yaml_ng::from_str(text).map_err(|err| err.to_string())
      }
      Self::Toml => toml::from_str(text).map_err(|err| err.to_string()),
    }
  }

  /// The schema the file points at itself, if any.
  pub fn pointer(
    self,
    text: &str,
    value: &serde_json::Value,
  ) -> Option<String> {
    match self {
      Self::Json => value.get("$schema")?.as_str().map(str::to_owned),
      Self::Yaml => text.lines().find_map(|line| {
        let comment = line.trim_start().strip_prefix('#')?;
        let rest =
          comment.trim_start().strip_prefix("yaml-language-server:")?;
        let url = rest.trim_start().strip_prefix("$schema=")?;
        Some(url.trim().to_owned())
      }),
      Self::Toml => text
        .lines()
        .map(str::trim)
        .take_while(|line| line.is_empty() || line.starts_with('#'))
        .find_map(|line| line.strip_prefix("#:schema"))
        .map(|url| url.trim().to_owned()),
    }
  }
}

/// A pointer as a URL: kept when it has a scheme, otherwise a path relative
/// to the file's folder.
pub fn resolve_url(pointer: &str, file: &path::Path) -> String {
  if pointer.contains("://") {
    return pointer.to_owned();
  }
  let dir = file.parent().unwrap_or(file);
  format!("file://{}", dir.join(pointer).display())
}
