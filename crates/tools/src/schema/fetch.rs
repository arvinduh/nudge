//! Disk-cached HTTP and `file://` schema fetching.

use std::fs;
use std::path;
use std::time;

use jsonschema;
use reqwest;
use serde_json;

/// How long a cached download stays fresh.
const MAX_AGE: time::Duration = time::Duration::from_hours(7 * 24);

/// How long one download may take.
const TIMEOUT: time::Duration = time::Duration::from_secs(10);

/// Downloads JSON through a cache folder. Also the retriever for `$ref`s
/// to other schemas.
#[derive(Clone)]
pub struct Fetcher {
  /// The cache folder.
  pub cache: path::PathBuf,
  /// HTTP `User-Agent` sent when downloading remote schemas.
  pub user_agent: String,
}

impl Fetcher {
  /// The JSON at `url`, from the cache while it is fresh.
  pub fn json(&self, url: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(&self.text(url)?).map_err(|err| err.to_string())
  }

  /// The text at `url`: a `file://` path is read directly; anything else
  /// comes from the cache while fresh, else is downloaded, else falls back
  /// to a stale copy.
  fn text(&self, url: &str) -> Result<String, String> {
    if let Some(file) = url.strip_prefix("file://") {
      return fs::read_to_string(file).map_err(|err| err.to_string());
    }
    let name: String = url
      .chars()
      .map(|c| {
        if c.is_ascii_alphanumeric() || c == '.' {
          c
        } else {
          '_'
        }
      })
      .collect();
    let cached = self.cache.join(name);
    let fresh = fs::metadata(&cached)
      .and_then(|meta| meta.modified())
      .ok()
      .and_then(|modified| modified.elapsed().ok())
      .is_some_and(|age| age < MAX_AGE);
    if fresh && let Ok(text) = fs::read_to_string(&cached) {
      return Ok(text);
    }
    match download(url, &self.user_agent) {
      Ok(text) => {
        // A cache that can't be written only costs a download next time.
        let _ = fs::create_dir_all(&self.cache);
        let _ = fs::write(&cached, &text);
        Ok(text)
      }
      Err(err) => fs::read_to_string(&cached).map_err(|_| err),
    }
  }
}

impl jsonschema::Retrieve for Fetcher {
  fn retrieve(
    &self,
    uri: &jsonschema::Uri<String>,
  ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
    Ok(self.json(uri.as_str())?)
  }
}

/// Downloads `url` as text.
fn download(url: &str, user_agent: &str) -> Result<String, String> {
  let client = reqwest::blocking::Client::builder()
    .timeout(TIMEOUT)
    .user_agent(user_agent)
    .build()
    .map_err(|err| err.to_string())?;
  client
    .get(url)
    .send()
    .and_then(reqwest::blocking::Response::error_for_status)
    .and_then(reqwest::blocking::Response::text)
    .map_err(|err| format!("cannot download {url}: {err}"))
}
