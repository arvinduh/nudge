//! Raw TOML and JSON Schema wire models for `nudge.toml`.

use std::collections;

#[cfg(feature = "schema")]
use schemars;
use serde;
use toml;

/// nudge's config: which tools format and check what agents edit, and which
/// shell commands agents may not run.
#[derive(serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(title = "nudge config"))]
pub struct Raw {
  /// The tools to run. A tool absent from this table never runs.
  #[serde(default)]
  pub tools: Tools,
  /// Any other tool: commands for files matching globs.
  #[serde(default)]
  pub command: Vec<RawCommand>,
  /// Shell commands to refuse. The first match wins.
  #[serde(default)]
  pub deny: Vec<RawDeny>,
}

/// The supported tools, each with its options.
///
/// An unknown key is collected rather than rejected, so a config written for
/// a newer nudge still loads, and its `[[deny]]` rules still hold. The schema
/// stays strict, so editors still flag the key.
#[derive(Default, serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(deny_unknown_fields))]
pub struct Tools {
  /// Formats Rust files after each edit (`true` or `{ toolchain = "..." }`).
  pub rustfmt: Option<Toggle<RustfmtOptions>>,
  /// Lints each Cargo workspace with an edited Rust file at stop (`true` or
  /// `{ deny_warnings = true }`).
  pub clippy: Option<Toggle<ClippyOptions>>,
  /// Formats Python files after each edit and lints them at stop (`true` or
  /// `{ fix = true }`).
  pub ruff: Option<Toggle<FixOptions>>,
  /// Type-checks edited Python files at stop (`true`).
  pub ty: Option<bool>,
  /// Formats JS, TS, JSON, CSS, Markdown and YAML after each edit and lints
  /// them at stop (`true` or `{ fix = true }`).
  pub biome: Option<Toggle<FixOptions>>,
  /// Flags uses of deprecated JS and TS APIs at stop (`true`), type-aware.
  /// A project's own oxlint config adds its other rules.
  pub oxlint: Option<bool>,
  /// Type-checks TypeScript projects with an edited `.ts` file at stop
  /// (`true`), from the nearest `tsconfig.json`. Svelte projects are left to
  /// svelte-check.
  pub tsc: Option<bool>,
  /// Formats TOML files after each edit (`true`).
  pub taplo: Option<bool>,
  /// Type-checks Svelte projects with an edited `.svelte` file at stop
  /// (`true`).
  #[serde(rename = "svelte-check")]
  pub svelte_check: Option<bool>,
  /// Validates edited JSON, YAML and TOML files at stop (`true`), against the
  /// schema they point to or the SchemaStore catalog's match. Files with
  /// neither are skipped.
  pub schema: Option<bool>,
  /// Keys this nudge doesn't know, such as a tool added in a later release.
  #[serde(flatten)]
  #[cfg_attr(feature = "schema", schemars(skip))]
  pub unknown: collections::BTreeMap<String, toml::Value>,
}

/// Enables a tool with `true`/`false`, or supplies its options table.
#[derive(serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum Toggle<T> {
  /// `true` turns the tool on with defaults; `false` leaves it off.
  Enabled(bool),
  /// Explicit options table (implies enabled).
  Options(T),
}

impl<T: Default> Toggle<T> {
  /// Extracts options when enabled, or `None` when explicitly `false`.
  pub fn into_options(self) -> Option<T> {
    match self {
      Self::Enabled(true) => Some(T::default()),
      Self::Enabled(false) => None,
      Self::Options(options) => Some(options),
    }
  }
}

/// Options for rustfmt.
#[derive(Default, serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct RustfmtOptions {
  /// The rustup toolchain, such as `nightly`, run as `rustfmt
  /// +<toolchain>`.
  pub toolchain: Option<String>,
}

/// Options for clippy.
#[derive(Default, serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ClippyOptions {
  /// Count warnings as problems too (`-D warnings`).
  #[serde(default)]
  pub deny_warnings: bool,
}

/// Options for a linter that can fix.
#[derive(Default, serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct FixOptions {
  /// Apply safe fixes first, then report what is left.
  #[serde(default)]
  pub fix: bool,
}

/// A tool without an adapter.
#[derive(serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "Command"))]
pub struct RawCommand {
  /// Globs for the files it handles, seen from the project root. `*`
  /// crosses `/`, so `*.sh` matches at any depth.
  pub files: Vec<String>,
  /// Runs after each edit. `{files}` becomes the edited paths; without it
  /// the command runs once per project. No shell runs it.
  pub format: Option<String>,
  /// Runs at stop, like `format`. A non-zero exit is a problem, and its
  /// output goes to the agent.
  pub check: Option<String>,
}

/// A shell command to refuse.
#[derive(serde::Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "Deny"))]
pub struct RawDeny {
  /// A regex searched for anywhere in the command line. Write it in single
  /// quotes so TOML keeps the backslashes.
  #[serde(rename = "match")]
  pub pattern: String,
  /// What the agent is told instead.
  pub reason: String,
}
