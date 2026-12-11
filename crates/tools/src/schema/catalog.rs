//! SchemaStore catalog compilation and path matching.

use std::path;

use globset;
use serde_json;

/// SchemaStore's catalog of schemas by file name.
pub const CATALOG_URL: &str =
  "https://www.schemastore.org/api/json/catalog.json";

/// The SchemaStore catalog, compiled for lookups by path.
pub struct Catalog {
  /// Patterns without a `/`, matched against the file name.
  names: globset::GlobSet,
  /// The schema URL of each pattern in `names`.
  name_urls: Vec<usize>,
  /// Patterns with a `/`, matched against the whole path.
  paths: globset::GlobSet,
  /// The schema URL of each pattern in `paths`.
  path_urls: Vec<usize>,
  /// The schema URLs, in catalog order.
  urls: Vec<String>,
}

impl Catalog {
  /// Compiles the catalog's `fileMatch` patterns. Patterns that don't
  /// compile, and negations, are left out.
  pub fn load(catalog: &serde_json::Value) -> Result<Self, String> {
    let mut names = globset::GlobSetBuilder::new();
    let mut paths = globset::GlobSetBuilder::new();
    let (mut name_urls, mut path_urls, mut urls) = (vec![], vec![], vec![]);
    let schemas = catalog["schemas"]
      .as_array()
      .ok_or("the catalog has no schemas")?;
    for schema in schemas {
      let Some(url) = schema["url"].as_str() else {
        continue;
      };
      let patterns = schema["fileMatch"].as_array().into_iter().flatten();
      for pattern in patterns.filter_map(serde_json::Value::as_str) {
        if pattern.starts_with('!') {
          continue;
        }
        let (builder, owners, pattern) = if pattern.contains('/') {
          let pattern = if pattern.starts_with("**/") {
            pattern.to_owned()
          } else {
            format!("**/{}", pattern.trim_start_matches('/'))
          };
          (&mut paths, &mut path_urls, pattern)
        } else {
          (&mut names, &mut name_urls, pattern.to_owned())
        };
        let Ok(glob) = globset::GlobBuilder::new(&pattern)
          .literal_separator(true)
          .build()
        else {
          continue;
        };
        builder.add(glob);
        owners.push(urls.len());
      }
      urls.push(url.to_owned());
    }
    Ok(Self {
      names: names.build().map_err(|err| err.to_string())?,
      name_urls,
      paths: paths.build().map_err(|err| err.to_string())?,
      path_urls,
      urls,
    })
  }

  /// The URL of the first catalog entry matching `file`, an absolute path.
  pub fn lookup(&self, file: &path::Path) -> Option<&str> {
    let name = file.file_name().map(path::Path::new);
    let by_name = name
      .into_iter()
      .flat_map(|name| self.names.matches(name))
      .map(|index| self.name_urls[index]);
    let by_path = self
      .paths
      .matches(file)
      .into_iter()
      .map(|index| self.path_urls[index]);
    let first = by_name.chain(by_path).min()?;
    Some(&self.urls[first])
  }
}
