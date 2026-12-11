//! Tool invocation and permission events (`PreToolUse`, `PermissionRequest`,
//! `PostToolUse`, and `PostToolUseFailure`).

use serde;
use serde_json;

use crate::input::Common;
use crate::output;
use crate::tool;

/// Provenance of an MCP tool's server.
#[derive(Debug, serde::Deserialize)]
pub struct McpServer {
  /// MCP server name.
  pub name: String,
  /// Configuration source (`"plugin"`, `"sdk"`, `"user"`, `"project"`, etc.).
  #[serde(default)]
  pub source: String,
}

/// Payload for `PreToolUse`.
#[derive(Debug, serde::Deserialize)]
pub struct PreToolUse {
  /// Tool call ID.
  #[serde(default)]
  pub tool_use_id: String,
  /// Typed tool name and parameters.
  #[serde(flatten)]
  pub tool: tool::ToolCall,
  /// MCP server metadata, present for MCP tool calls.
  #[serde(default)]
  pub mcp_server: Option<McpServer>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PreToolUse {
  /// Allows the tool call without prompting.
  #[must_use]
  pub fn allow(&self) -> output::Output {
    output::Output::pre_tool_allow(None, None, None)
  }

  /// Denies the tool call with `reason`.
  #[must_use]
  pub fn deny(&self, reason: impl Into<String>) -> output::Output {
    output::Output::pre_tool_deny(reason, None)
  }

  /// Prompts the user for permission with `reason`.
  #[must_use]
  pub fn ask(&self, reason: impl Into<String>) -> output::Output {
    output::Output::pre_tool_ask(reason, None)
  }

  /// Defers the tool call in `-p` headless mode.
  #[must_use]
  pub fn defer(&self) -> output::Output {
    output::Output::pre_tool_defer(None)
  }

  /// Adds non-blocking `additionalContext` alongside the tool call.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::pre_tool_context(note)
  }
}

/// Payload for `PermissionRequest`.
#[derive(Debug, serde::Deserialize)]
pub struct PermissionRequest {
  /// Typed tool name and parameters.
  #[serde(flatten)]
  pub tool: tool::ToolCall,
  /// MCP server metadata, present for MCP tool calls.
  #[serde(default)]
  pub mcp_server: Option<McpServer>,
  /// Suggested permission updates offered for the prompt.
  #[serde(default)]
  pub permission_suggestions: Vec<serde_json::Value>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PermissionRequest {
  /// Grants the permission request.
  #[must_use]
  pub fn allow(&self) -> output::Output {
    output::Output::permission_allow(None, Vec::new())
  }

  /// Denies the permission request with `message`.
  #[must_use]
  pub fn deny(&self, message: impl Into<String>) -> output::Output {
    let msg = message.into();
    output::Output::permission_deny(Some(&msg), None)
  }
}

/// Payload for `PostToolUse`.
#[derive(Debug, serde::Deserialize)]
pub struct PostToolUse {
  /// Tool call ID.
  #[serde(default)]
  pub tool_use_id: String,
  /// Typed tool name and parameters.
  #[serde(flatten)]
  pub tool: tool::ToolCall,
  /// Result returned by the tool.
  #[serde(default)]
  pub tool_response: serde_json::Value,
  /// Tool execution duration in milliseconds, when reported.
  #[serde(default)]
  pub duration_ms: Option<u64>,
  /// MCP server metadata, present for MCP tool calls.
  #[serde(default)]
  pub mcp_server: Option<McpServer>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PostToolUse {
  /// Adds `additionalContext` next to the tool result.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::post_tool_context(note)
  }
}

/// Payload for `PostToolUseFailure`.
#[derive(Debug, serde::Deserialize)]
pub struct PostToolUseFailure {
  /// Tool call ID.
  #[serde(default)]
  pub tool_use_id: String,
  /// Typed tool name and parameters.
  #[serde(flatten)]
  pub tool: tool::ToolCall,
  /// Error description.
  #[serde(default)]
  pub error: String,
  /// Whether the failure was caused by an interrupt.
  #[serde(default)]
  pub is_interrupt: Option<bool>,
  /// Common session metadata.
  #[serde(flatten)]
  pub common: Common,
}

impl PostToolUseFailure {
  /// Adds `additionalContext` alongside the tool error.
  #[must_use]
  pub fn context(&self, note: impl Into<String>) -> output::Output {
    output::Output::post_tool_failure_context(note)
  }
}
