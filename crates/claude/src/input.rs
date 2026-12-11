//! Claude Code hook stdin payload models, `SessionSource`, and JSON decoder.

mod session;
mod tool;

use std::path;

use serde;
use serde_json;

use crate::Error;

pub use session::{
  InstructionsLoaded, Notification, PostCompact, PreCompact, SessionEnd,
  SessionStart, Stop, SubagentStart, SubagentStop, UserPromptSubmit,
};
pub use tool::{
  McpServer, PermissionRequest, PostToolUse, PostToolUseFailure, PreToolUse,
};

/// Fields shared across Claude Code hook payloads.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Common {
  /// Current session identifier.
  pub session_id: String,
  /// UUID identifying the user prompt currently being processed.
  pub prompt_id: Option<String>,
  /// Path to the conversation transcript JSONL file.
  pub transcript_path: path::PathBuf,
  /// Current working directory when the hook is invoked.
  pub cwd: path::PathBuf,
  /// Path to the session's scratchpad directory, when available.
  pub scratchpad_dir: Option<path::PathBuf>,
  /// Current permission mode (`"default"`, `"plan"`, `"acceptEdits"`, etc.).
  pub permission_mode: Option<String>,
  /// Unique identifier for the subagent or teammate, when applicable.
  pub agent_id: Option<String>,
  /// Agent name (for example, `"Explore"`), when running as or in an agent.
  pub agent_type: Option<String>,
}

/// How a Claude Code session started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionSource {
  /// New session (`"startup"`).
  Startup,
  /// Resumed session (`"resume"`).
  Resume,
  /// After `/clear` (`"clear"`).
  Clear,
  /// After compaction (`"compact"`).
  Compact,
  /// Forked from an existing session (`"fork"`).
  Fork,
  /// Any other unrecognized source string.
  Other(String),
}

/// Every hook event Claude Code sends on stdin.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "hook_event_name")]
pub enum Event {
  /// Fires when a session starts, resumes, clears, compacts, or forks.
  SessionStart(SessionStart),
  /// Fires when a `CLAUDE.md` or `.claude/rules/*.md` file loads.
  InstructionsLoaded(InstructionsLoaded),
  /// Fires when a user submits a prompt, before Claude processes it.
  UserPromptSubmit(UserPromptSubmit),
  /// Fires before a tool executes.
  PreToolUse(PreToolUse),
  /// Fires when Claude Code is about to prompt for tool permission.
  PermissionRequest(PermissionRequest),
  /// Fires after a tool completes successfully.
  PostToolUse(PostToolUse),
  /// Fires after a tool fails.
  PostToolUseFailure(PostToolUseFailure),
  /// Fires when Claude Code sends a notification.
  Notification(Notification),
  /// Fires when a subagent spawns.
  SubagentStart(SubagentStart),
  /// Fires when a subagent finishes.
  SubagentStop(SubagentStop),
  /// Fires when the main agent finishes responding.
  Stop(Stop),
  /// Fires before conversation compaction runs.
  PreCompact(PreCompact),
  /// Fires after conversation compaction finishes.
  PostCompact(PostCompact),
  /// Fires when a session ends.
  SessionEnd(SessionEnd),
  /// Any other Claude Code hook event not modeled explicitly.
  #[serde(other)]
  Unknown,
}

impl Event {
  /// Common metadata shared by all recognized Claude Code events.
  #[must_use]
  pub fn common(&self) -> Option<&Common> {
    match self {
      Self::SessionStart(e) => Some(&e.common),
      Self::InstructionsLoaded(e) => Some(&e.common),
      Self::UserPromptSubmit(e) => Some(&e.common),
      Self::PreToolUse(e) => Some(&e.common),
      Self::PermissionRequest(e) => Some(&e.common),
      Self::PostToolUse(e) => Some(&e.common),
      Self::PostToolUseFailure(e) => Some(&e.common),
      Self::Notification(e) => Some(&e.common),
      Self::SubagentStart(e) => Some(&e.common),
      Self::SubagentStop(e) => Some(&e.common),
      Self::Stop(e) => Some(&e.common),
      Self::PreCompact(e) => Some(&e.common),
      Self::PostCompact(e) => Some(&e.common),
      Self::SessionEnd(e) => Some(&e.common),
      Self::Unknown => None,
    }
  }
}

/// Decodes one Claude Code stdin JSON payload into its concrete `Event`.
///
/// # Errors
///
/// Returns `Error` when `json` is malformed or cannot deserialize into `Event`.
pub fn decode(json: &str) -> Result<Event, Error> {
  Ok(serde_json::from_str(json)?)
}
