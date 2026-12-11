//! Safe, event-scoped Claude Code stdout responses over private `raw` codecs.

use serde;
use serde_json;

use crate::Error;
use crate::raw;

/// A Claude Code stdout hook response.
///
/// Constructed only via event-scoped constructors so `hookEventName` and
/// decision fields always match a valid Claude Code schema.
#[derive(Debug, Default, serde::Serialize)]
#[serde(transparent)]
pub struct Output(raw::output::Output);

impl Output {
  /// True when no output fields are populated (so nothing should be printed).
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  /// Standalone user-only warning (`systemMessage`).
  #[must_use]
  pub fn system_message(message: impl Into<String>) -> Self {
    Self::default().with_system_message(message)
  }

  /// Attaches a user-only `systemMessage` banner to this output.
  #[must_use]
  pub fn with_system_message(mut self, message: impl Into<String>) -> Self {
    self.0.system_message = Some(message.into());
    self
  }

  /// Stops Claude entirely after the hook runs, showing `stop_reason` to the
  /// user.
  #[must_use]
  pub fn with_stop(mut self, stop_reason: impl Into<String>) -> Self {
    self.0.continue_running = Some(false);
    self.0.stop_reason = Some(stop_reason.into());
    self
  }

  /// Attaches an allowlisted OSC/BEL terminal escape sequence.
  #[must_use]
  pub fn with_terminal_sequence(mut self, seq: impl Into<String>) -> Self {
    self.0.terminal_sequence = Some(seq.into());
    self
  }

  /// Adds `additionalContext` at `SessionStart`.
  #[must_use]
  pub fn session_start_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::SessionStart {
        additional_context: Some(note.into()),
        initial_user_message: None,
        session_title: None,
        watch_paths: Vec::new(),
        reload_skills: None,
      }),
      ..raw::output::Output::default()
    })
  }

  /// Adds `additionalContext` on `UserPromptSubmit`.
  #[must_use]
  pub fn prompt_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::UserPromptSubmit {
        additional_context: Some(note.into()),
        session_title: None,
        suppress_original_prompt: None,
      }),
      ..raw::output::Output::default()
    })
  }

  /// Blocks `UserPromptSubmit` with `reason`.
  #[must_use]
  pub fn prompt_block(reason: impl Into<String>) -> Self {
    Self(raw::output::Output {
      decision: Some(raw::output::TopDecision::Block),
      reason: Some(reason.into()),
      ..raw::output::Output::default()
    })
  }

  /// Allows a `PreToolUse` call without prompting.
  #[must_use]
  pub fn pre_tool_allow(
    reason: Option<&str>,
    updated_input: Option<serde_json::Value>,
    context: Option<&str>,
  ) -> Self {
    pre_tool(
      Some(raw::output::PermissionDecision::Allow),
      reason.map(str::to_owned),
      updated_input,
      context.map(str::to_owned),
    )
  }

  /// Denies a `PreToolUse` call with `reason` and optional `additionalContext`.
  #[must_use]
  pub fn pre_tool_deny(
    reason: impl Into<String>,
    context: Option<&str>,
  ) -> Self {
    pre_tool(
      Some(raw::output::PermissionDecision::Deny),
      Some(reason.into()),
      None,
      context.map(str::to_owned),
    )
  }

  /// Prompts the user for a `PreToolUse` call with `reason`.
  #[must_use]
  pub fn pre_tool_ask(
    reason: impl Into<String>,
    context: Option<&str>,
  ) -> Self {
    pre_tool(
      Some(raw::output::PermissionDecision::Ask),
      Some(reason.into()),
      None,
      context.map(str::to_owned),
    )
  }

  /// Defers a `PreToolUse` call in `-p` headless mode.
  #[must_use]
  pub fn pre_tool_defer(context: Option<&str>) -> Self {
    pre_tool(
      Some(raw::output::PermissionDecision::Defer),
      None,
      None,
      context.map(str::to_owned),
    )
  }

  /// Adds non-blocking `additionalContext` on `PreToolUse`.
  #[must_use]
  pub fn pre_tool_context(note: impl Into<String>) -> Self {
    pre_tool(None, None, None, Some(note.into()))
  }

  /// Grants a `PermissionRequest` with optional input/rule updates.
  #[must_use]
  pub fn permission_allow(
    updated_input: Option<serde_json::Value>,
    updated_permissions: Vec<serde_json::Value>,
  ) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::PermissionRequest {
        decision: raw::output::PermissionRequestDecision::Allow {
          updated_input,
          updated_permissions,
        },
      }),
      ..raw::output::Output::default()
    })
  }

  /// Denies a `PermissionRequest`.
  #[must_use]
  pub fn permission_deny(
    message: Option<&str>,
    interrupt: Option<bool>,
  ) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::PermissionRequest {
        decision: raw::output::PermissionRequestDecision::Deny {
          message: message.map(str::to_owned),
          interrupt,
        },
      }),
      ..raw::output::Output::default()
    })
  }

  /// Adds `additionalContext` on `PostToolUse`.
  #[must_use]
  pub fn post_tool_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::PostToolUse {
        additional_context: Some(note.into()),
        classifier_context: None,
        updated_tool_output: None,
      }),
      ..raw::output::Output::default()
    })
  }

  /// Adds `additionalContext` on `PostToolUseFailure`.
  #[must_use]
  pub fn post_tool_failure_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::PostToolUseFailure {
        additional_context: Some(note.into()),
      }),
      ..raw::output::Output::default()
    })
  }

  /// Blocks `Stop` or `SubagentStop` with `reason`.
  #[must_use]
  pub fn stop_block(reason: impl Into<String>) -> Self {
    Self(raw::output::Output {
      decision: Some(raw::output::TopDecision::Block),
      reason: Some(reason.into()),
      ..raw::output::Output::default()
    })
  }

  /// Adds non-error `additionalContext` on `Stop`.
  #[must_use]
  pub fn stop_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::Stop {
        additional_context: Some(note.into()),
      }),
      ..raw::output::Output::default()
    })
  }

  /// Adds non-error `additionalContext` on `SubagentStop`.
  #[must_use]
  pub fn subagent_stop_context(note: impl Into<String>) -> Self {
    Self(raw::output::Output {
      specific: Some(raw::output::HookSpecificOutput::SubagentStop {
        additional_context: Some(note.into()),
      }),
      ..raw::output::Output::default()
    })
  }
}

/// Builds a `PreToolUse` output envelope.
fn pre_tool(
  permission_decision: Option<raw::output::PermissionDecision>,
  reason: Option<String>,
  updated_input: Option<serde_json::Value>,
  context: Option<String>,
) -> Output {
  Output(raw::output::Output {
    specific: Some(raw::output::HookSpecificOutput::PreToolUse {
      permission_decision,
      permission_decision_reason: reason,
      updated_input,
      additional_context: context,
    }),
    ..raw::output::Output::default()
  })
}

/// Serializes a non-empty Claude Code `Output` to JSON, returning `None` when
/// empty.
///
/// # Errors
///
/// Returns `Error` if serialization fails.
pub fn encode(output: &Output) -> Result<Option<String>, Error> {
  if output.is_empty() {
    return Ok(None);
  }
  Ok(Some(serde_json::to_string(output)?))
}
