//! `nudge schema`: returns the config's JSON Schema, committed as
//! `config.schema.json` for editors.

use nudge::config;
use serde_json;

use crate::cli;

/// Arguments for `nudge schema`.
#[derive(clap::Args)]
pub struct SchemaArgs {}

impl SchemaArgs {
  /// Builds the schema as pretty JSON.
  #[expect(
    clippy::unused_self,
    reason = "every command runs as `Args::run(self)`"
  )]
  pub fn run(self) -> cli::Output {
    let schema = config::schema();
    let text = serde_json::to_string_pretty(&schema)
      .unwrap_or_else(|_| schema.to_string());
    cli::Output::stdout(text)
  }
}
