//! Raw wire serialization models for Claude Code stdout JSON responses.

use std::path;

use serde;
use serde_json;

/// Top-level `decision` value used by `UserPromptSubmit`, `PostToolUse`, and
/// `Stop`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TopDecision {
  /// Blocks the prompt, post-tool turn, or stop.
  Block,
}

/// Top-level JSON output envelope returned on stdout.
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
  /// If `false`, Claude stops processing entirely after the hook runs.
  #[serde(rename = "continue", skip_serializing_if = "Option::is_none")]
  pub continue_running: Option<bool>,
  /// Message shown to the user when `continue_running` is `Some(false)`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub stop_reason: Option<String>,
  /// Retained for Claude Code schema compatibility (`false` default).
  #[serde(rename = "suppressOutput", skip_serializing_if = "Option::is_none")]
  pub suppress: Option<bool>,
  /// Warning message shown to the user only.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub system_message: Option<String>,
  /// Allowlisted OSC/BEL terminal escape sequence emitted by Claude Code.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub terminal_sequence: Option<String>,
  /// Top-level block decision (`UserPromptSubmit`, `PostToolUse`, `Stop`).
  #[serde(skip_serializing_if = "Option::is_none")]
  pub decision: Option<TopDecision>,
  /// Explanation paired with `decision: Some(TopDecision::Block)`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
  /// Event-specific output payload.
  #[serde(
    rename = "hookSpecificOutput",
    skip_serializing_if = "Option::is_none"
  )]
  pub specific: Option<HookSpecificOutput>,
}

impl Output {
  /// True when no output fields are populated.
  pub fn is_empty(&self) -> bool {
    self.continue_running.is_none()
      && self.stop_reason.is_none()
      && self.suppress.is_none()
      && self.system_message.is_none()
      && self.terminal_sequence.is_none()
      && self.decision.is_none()
      && self.reason.is_none()
      && self.specific.is_none()
  }
}

/// `permissionDecision` for `PreToolUse`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionDecision {
  /// Allows the tool call without prompting.
  Allow,
  /// Denies the tool call and sends `permissionDecisionReason` to Claude.
  Deny,
  /// Forces the permission prompt for the user.
  Ask,
  /// Defers the tool call in `-p` headless mode.
  Defer,
}

/// `decision` payload for `PermissionRequest`.
#[derive(Debug, serde::Serialize)]
#[serde(tag = "behavior", rename_all = "snake_case")]
pub enum PermissionRequestDecision {
  /// Grants the permission request, optionally rewriting input or rules.
  Allow {
    /// Replacement `tool_input` parameters.
    #[serde(rename = "updatedInput", skip_serializing_if = "Option::is_none")]
    updated_input: Option<serde_json::Value>,
    /// Permission rule updates to apply.
    #[serde(
      rename = "updatedPermissions",
      skip_serializing_if = "Vec::is_empty"
    )]
    updated_permissions: Vec<serde_json::Value>,
  },
  /// Denies the permission request.
  Deny {
    /// Reason sent to Claude.
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    /// If `true`, stops Claude entirely.
    #[serde(skip_serializing_if = "Option::is_none")]
    interrupt: Option<bool>,
  },
}

/// Event-specific payloads nested under `hookSpecificOutput`.
#[derive(Debug, serde::Serialize)]
#[serde(tag = "hookEventName")]
pub enum HookSpecificOutput {
  /// Output for `SessionStart`.
  #[serde(rename_all = "camelCase")]
  SessionStart {
    /// Context added before the first prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    /// First user message when running with `-p`.
    #[serde(skip_serializing_if = "Option::is_none")]
    initial_user_message: Option<String>,
    /// Custom session title.
    #[serde(skip_serializing_if = "Option::is_none")]
    session_title: Option<String>,
    /// Paths to watch for `FileChanged` events.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    watch_paths: Vec<path::PathBuf>,
    /// Re-scans skill directories after `SessionStart` hooks finish.
    #[serde(skip_serializing_if = "Option::is_none")]
    reload_skills: Option<bool>,
  },
  /// Output for `UserPromptSubmit`.
  #[serde(rename_all = "camelCase")]
  UserPromptSubmit {
    /// Context added alongside the submitted prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    /// Custom session title.
    #[serde(skip_serializing_if = "Option::is_none")]
    session_title: Option<String>,
    /// Omits original prompt text when blocking.
    #[serde(skip_serializing_if = "Option::is_none")]
    suppress_original_prompt: Option<bool>,
  },
  /// Output for `PreToolUse`.
  #[serde(rename_all = "camelCase")]
  PreToolUse {
    /// Gate decision (`Allow`, `Deny`, `Ask`, `Defer`).
    #[serde(skip_serializing_if = "Option::is_none")]
    permission_decision: Option<PermissionDecision>,
    /// Explanation shown to Claude (`Deny`) or user (`Allow`/`Ask`).
    #[serde(skip_serializing_if = "Option::is_none")]
    permission_decision_reason: Option<String>,
    /// Modified `tool_input` parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_input: Option<serde_json::Value>,
    /// Non-blocking context added alongside the tool call.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
  },
  /// Output for `PermissionRequest`.
  #[serde(rename_all = "camelCase")]
  PermissionRequest {
    /// Permission grant or denial.
    decision: PermissionRequestDecision,
  },
  /// Output for `PostToolUse`.
  #[serde(rename_all = "camelCase")]
  PostToolUse {
    /// Context added next to the tool result.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
    /// Short note for the auto-mode classifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    classifier_context: Option<String>,
    /// Replacement tool output sent to Claude.
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_tool_output: Option<serde_json::Value>,
  },
  /// Output for `PostToolUseFailure`.
  #[serde(rename_all = "camelCase")]
  PostToolUseFailure {
    /// Context added alongside the tool error.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
  },
  /// Output for `Stop`.
  #[serde(rename_all = "camelCase")]
  Stop {
    /// Non-error feedback causing Claude to continue.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
  },
  /// Output for `SubagentStop`.
  #[serde(rename_all = "camelCase")]
  SubagentStop {
    /// Non-error feedback for the subagent.
    #[serde(skip_serializing_if = "Option::is_none")]
    additional_context: Option<String>,
  },
}
