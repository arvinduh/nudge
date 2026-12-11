//! Session, prompt, notification, subagent, compaction, and stop events.

use std::path;

use serde;
use serde_json;

use crate::input::Common;
use crate::input::SessionSource;
use crate::output;

/// Deserializes `SessionStart.source`, mapping `""` to `None`.
fn deserialize_source<'de, D>(
  deserializer: D,
) -> Result<Option<SessionSource>, D::Error>
where
  D: serde::Deserializer<'de>,
{
  let raw: Option<String> = serde::Deserialize::deserialize(deserializer)?;
  Ok(raw.and_then(|source| match source.as_str() {
    "" => None,
    "startup" => Some(SessionSource::Startup),
    "resume" => Some(SessionSource::Resume),
    "clear" => Some(SessionSource::Clear),
    "compact" => Some(SessionSource::Compact),
    "fork" => Some(SessionSource::Fork),
    _ => Some(SessionSource::Other(source)),
  }))
}

/// Payload for `SessionStart`.
#[derive(Debug, serde::Deserialize)]
pub struct SessionStart {
  /// How the session started, when present.
  #[serde(default, deserialize_with = "deserialize_source")]
  pub source: Option<SessionSource>,
  /// Active model identifier, when supplied.
  #[serde(default)]
  pub model: Option<String>,
  /// Custom session title, when set.
  #[serde(default)]
  pub session_title: Option<String>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl SessionStart {
  /// Adds `additionalContext` before the first prompt.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::session_start_context(note)
  }
}

/// Payload for `InstructionsLoaded`.
#[derive(Debug, serde::Deserialize)]
pub struct InstructionsLoaded {
  /// Absolute path to the loaded instruction file.
  pub file_path: path::PathBuf,
  /// Scope (`"User"`, `"Project"`, `"Local"`, or `"Managed"`).
  #[serde(default)]
  pub memory_type: String,
  /// Why the file loaded (`"session_start"`, `"path_glob_match"`, etc.).
  #[serde(default)]
  pub load_reason: String,
  /// Glob patterns from `paths:` frontmatter, when present.
  #[serde(default)]
  pub globs: Vec<String>,
  /// File whose access triggered lazy loading.
  #[serde(default)]
  pub trigger_file_path: Option<path::PathBuf>,
  /// Parent file that included this one.
  #[serde(default)]
  pub parent_file_path: Option<path::PathBuf>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `UserPromptSubmit`.
#[derive(Debug, serde::Deserialize)]
pub struct UserPromptSubmit {
  /// Submitted prompt text.
  #[serde(default)]
  pub prompt: String,
  /// Custom session title, when set.
  #[serde(default)]
  pub session_title: Option<String>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl UserPromptSubmit {
  /// Adds `additionalContext` alongside the submitted prompt.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::prompt_context(note)
  }

  /// Blocks the prompt with `reason`.
  #[must_use]
  pub fn block(&self, reason: impl Into<String>) -> output::Output {
    output::Output::prompt_block(reason)
  }
}

/// Payload for `Notification`.
#[derive(Debug, serde::Deserialize)]
pub struct Notification {
  /// Notification body.
  #[serde(default)]
  pub message: String,
  /// Optional notification title.
  #[serde(default)]
  pub title: Option<String>,
  /// Notification category (`"permission_prompt"`, etc.).
  #[serde(default)]
  pub notification_type: String,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `SubagentStart`.
#[derive(Debug, serde::Deserialize)]
pub struct SubagentStart {
  /// Common session metadata (includes `agent_id` and `agent_type`).
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `SubagentStop`.
#[derive(Debug, serde::Deserialize)]
pub struct SubagentStop {
  /// True when already continuing from a prior stop hook.
  #[serde(default)]
  pub stop_hook_active: bool,
  /// Path to the subagent's own transcript JSONL.
  #[serde(default)]
  pub agent_transcript_path: Option<path::PathBuf>,
  /// Final response text from the subagent.
  #[serde(default)]
  pub last_assistant_message: Option<String>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl SubagentStop {
  /// Blocks the subagent from stopping with `reason`.
  #[must_use]
  pub fn block(&self, reason: impl Into<String>) -> output::Output {
    output::Output::stop_block(reason)
  }

  /// Adds non-error `additionalContext` for the subagent.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::subagent_stop_context(note)
  }
}

/// Payload for `Stop`.
#[derive(Debug, serde::Deserialize)]
pub struct Stop {
  /// True when Claude is continuing because a stop hook blocked.
  #[serde(default)]
  pub stop_hook_active: bool,
  /// Final response text from Claude.
  #[serde(default)]
  pub last_assistant_message: Option<String>,
  /// In-flight background tasks, when reported.
  #[serde(default)]
  pub background_tasks: Vec<serde_json::Value>,
  /// Session-scoped scheduled crons, when reported.
  #[serde(default)]
  pub session_crons: Vec<serde_json::Value>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl Stop {
  /// Blocks Claude from stopping with `reason`.
  #[must_use]
  pub fn block(&self, reason: impl Into<String>) -> output::Output {
    output::Output::stop_block(reason)
  }

  /// Adds non-error `additionalContext`, continuing the conversation.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::stop_context(note)
  }
}

/// Payload for `PreCompact`.
#[derive(Debug, serde::Deserialize)]
pub struct PreCompact {
  /// Compaction trigger (`"manual"` or `"auto"`).
  #[serde(default)]
  pub trigger: String,
  /// Custom instructions passed to `/compact`.
  #[serde(default)]
  pub custom_instructions: Option<String>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `PostCompact`.
#[derive(Debug, serde::Deserialize)]
pub struct PostCompact {
  /// Compaction trigger (`"manual"` or `"auto"`).
  #[serde(default)]
  pub trigger: String,
  /// Summary produced by compaction.
  #[serde(default)]
  pub compact_summary: String,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `SessionEnd`.
#[derive(Debug, serde::Deserialize)]
pub struct SessionEnd {
  /// Why the session ended.
  #[serde(default)]
  pub reason: String,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}
