//! Antigravity hook stdin payload models and JSON decoder.

use std::path;

use serde;
use serde_json;

use crate::Error;
use crate::output;
use crate::tool;

/// Fields included on every Antigravity hook payload.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Common {
  /// The unique UUID of the active agent conversation.
  pub conversation_id: String,
  /// Absolute directory paths of mounted workspaces.
  pub workspace_paths: Vec<path::PathBuf>,
  /// Absolute path to the conversation's `transcript.jsonl`.
  pub transcript_path: path::PathBuf,
  /// Absolute path to the conversation's artifact directory.
  pub artifact_directory_path: path::PathBuf,
  /// Model identifier handling the invocation.
  pub model_name: String,
  /// Most recent user prompt in the conversation.
  pub last_user_input: String,
  /// Agent's default working directory; empty when there is no workspace.
  pub cwd: path::PathBuf,
}

impl Common {
  /// Resolves `cwd`, falling back to the first workspace path when empty.
  #[must_use]
  pub fn resolved_cwd(&self) -> path::PathBuf {
    if self.cwd.as_os_str().is_empty()
      && let Some(first) = self.workspace_paths.first()
    {
      return first.clone();
    }
    self.cwd.clone()
  }
}

/// Every hook event Antigravity sends on stdin.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "hookEventName")]
pub enum Event {
  /// Fires once when a new conversation starts, before the first model call.
  SessionStart(SessionStart),
  /// Fires before a tool is executed.
  PreToolUse(PreToolUse),
  /// Fires after a tool completes.
  PostToolUse(PostToolUse),
  /// Fires before the model is called.
  PreInvocation(PreInvocation),
  /// Fires immediately after each model invocation completes.
  PostInvocation(PostInvocation),
  /// Fires when the execution loop terminates.
  Stop(Stop),
  /// Any future or unrecognized hook event.
  #[serde(other)]
  Unknown,
}

impl Event {
  /// Common metadata shared by all recognized Antigravity events.
  #[must_use]
  pub fn common(&self) -> Option<&Common> {
    match self {
      Self::SessionStart(e) => Some(&e.common),
      Self::PreToolUse(e) => Some(&e.common),
      Self::PostToolUse(e) => Some(&e.common),
      Self::PreInvocation(e) => Some(&e.common),
      Self::PostInvocation(e) => Some(&e.common),
      Self::Stop(e) => Some(&e.common),
      Self::Unknown => None,
    }
  }
}

/// Payload for `SessionStart`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStart {
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl SessionStart {
  /// Injects a system instruction into the conversation at session start.
  #[must_use]
  pub fn note(&self, message: impl Into<String>) -> output::Output {
    output::Output::session_start_note(message)
  }
}

/// Payload for `PreToolUse`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolUse {
  /// Details of the proposed tool call.
  pub tool_call: tool::ToolCall,
  /// 0-based index of the current trajectory step.
  #[serde(default)]
  pub step_idx: u64,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PreToolUse {
  /// Allows the tool call to proceed under default policy.
  #[must_use]
  pub fn allow(&self) -> output::Output {
    output::Output::pre_tool_allow()
  }

  /// Auto-approves the tool call when policy would otherwise prompt.
  #[must_use]
  pub fn auto_approve(&self) -> output::Output {
    output::Output::pre_tool_auto_approve()
  }

  /// Hard-denies the tool call with `reason`.
  #[must_use]
  pub fn deny(&self, reason: impl Into<String>) -> output::Output {
    output::Output::pre_tool_deny(reason)
  }

  /// Prompts the user for approval with `reason`.
  #[must_use]
  pub fn ask(&self, reason: impl Into<String>) -> output::Output {
    output::Output::pre_tool_ask(reason)
  }
  /// Always prompts the user for approval with `reason`, ignoring cached
  /// permissions.
  #[must_use]
  pub fn force_ask(&self, reason: impl Into<String>) -> output::Output {
    output::Output::pre_tool_force_ask(reason)
  }

  /// Denies unless a prior grant exists.
  #[must_use]
  pub fn deny_unless_prior_grant(
    &self,
    reason: impl Into<String>,
  ) -> output::Output {
    output::Output::pre_tool_deny_unless_prior_grant(reason)
  }
}

/// Payload for `PostToolUse`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostToolUse {
  /// Details of the executed tool call.
  pub tool_call: tool::ToolCall,
  /// 0-based index of the completed step.
  #[serde(default)]
  pub step_idx: u64,
  /// Detailed runtime error message if the tool failed.
  #[serde(default)]
  pub error: Option<String>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

/// Payload for `PreInvocation`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreInvocation {
  /// 0-indexed sequence number of the current model invocation.
  #[serde(default)]
  pub invocation_num: u64,
  /// Number of steps currently in the trajectory.
  #[serde(default)]
  pub initial_num_steps: u64,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PreInvocation {
  /// Injects a system instruction before calling the model.
  #[must_use]
  pub fn note(&self, message: impl Into<String>) -> output::Output {
    output::Output::pre_invocation_note(message)
  }

  /// Terminates execution before calling the model, displaying `message`.
  #[must_use]
  pub fn terminate(&self, message: impl Into<String>) -> output::Output {
    output::Output::pre_invocation_terminate(message)
  }
}

/// Payload for `PostInvocation`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInvocation {
  /// 0-indexed sequence number of the completed model invocation.
  #[serde(default)]
  pub invocation_num: u64,
  /// Number of steps in the trajectory.
  #[serde(default)]
  pub initial_num_steps: u64,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PostInvocation {
  /// Injects steps and/or flow control after model invocation completes.
  #[must_use]
  pub fn respond(
    &self,
    steps: Vec<output::Step>,
    behavior: Option<output::PostBehavior>,
  ) -> output::Output {
    output::Output::post_invocation(steps, behavior)
  }
}

/// Payload for `Stop`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stop {
  /// Sequence number of the execution attempt.
  #[serde(default)]
  pub execution_num: u64,
  /// Why the execution loop stopped (e.g. `"NO_TOOL_CALL"`).
  #[serde(default)]
  pub termination_reason: String,
  /// Error message if termination was caused by a system error.
  #[serde(default)]
  pub error: Option<String>,
  /// True when all background commands and async tasks have finished.
  #[serde(default)]
  pub fully_idle: bool,
  /// True when this turn is already a continuation from an earlier `Stop`.
  #[serde(default)]
  pub continuation_active: bool,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl Stop {
  /// Prevents the agent from stopping and injects `reason` into context.
  #[must_use]
  pub fn continue_with(&self, reason: impl Into<String>) -> output::Output {
    output::Output::stop_continue(reason)
  }
}

/// Decodes one Antigravity stdin JSON payload into its concrete `Event`.
///
/// # Errors
///
/// Returns `Error` when `json` is malformed or cannot deserialize into `Event`.
pub fn decode(json: &str) -> Result<Event, Error> {
  Ok(serde_json::from_str(json)?)
}
