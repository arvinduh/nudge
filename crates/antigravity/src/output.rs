//! Safe, event-scoped Antigravity stdout responses over private `raw` codecs.

use serde;
use serde_json;

use crate::Error;
use crate::raw;

/// A step injected into Antigravity's trajectory via `SessionStart`,
/// `PreInvocation`, or `PostInvocation`.
#[derive(Debug)]
pub enum Step {
  /// Out-of-band system instruction for the agent.
  System {
    /// Instruction text.
    message: String,
    /// Optional metadata.
    metadata: Option<serde_json::Value>,
  },
  /// User message added to the trajectory.
  User(String),
}

/// Flow-control override for `PostInvocation`.
#[derive(Debug, Clone, Copy)]
pub enum PostBehavior {
  /// Forces the execution loop to continue.
  ForceContinue,
  /// Forces the execution loop to terminate.
  Terminate,
}

/// An Antigravity stdout hook response.
///
/// Constructed only via event-scoped constructors so every output matches a
/// valid Antigravity schema.
#[derive(Debug, serde::Serialize)]
#[serde(transparent)]
pub struct Output(raw::output::Output);

impl Output {
  /// Injects a system message at `SessionStart`.
  #[must_use]
  pub fn session_start_note(message: impl Into<String>) -> Self {
    Self::session_start_inject(vec![Step::System {
      message: message.into(),
      metadata: None,
    }])
  }

  /// Injects custom `Step`s at `SessionStart`.
  #[must_use]
  pub fn session_start_inject(steps: Vec<Step>) -> Self {
    Self(raw::output::Output::SessionStart(
      raw::output::SessionStartOutput {
        inject_steps: into_raw_steps(steps),
      },
    ))
  }

  /// Injects a system message before model invocation (`PreInvocation`).
  #[must_use]
  pub fn pre_invocation_note(message: impl Into<String>) -> Self {
    Self::pre_invocation_inject(vec![Step::System {
      message: message.into(),
      metadata: None,
    }])
  }

  /// Injects custom `Step`s before model invocation (`PreInvocation`).
  #[must_use]
  pub fn pre_invocation_inject(steps: Vec<Step>) -> Self {
    Self(raw::output::Output::PreInvocation(
      raw::output::PreInvocationOutput {
        inject_steps: into_raw_steps(steps),
        termination_behavior: None,
      },
    ))
  }

  /// Terminates execution before model invocation (`PreInvocation`).
  #[must_use]
  pub fn pre_invocation_terminate(user_message: impl Into<String>) -> Self {
    Self(raw::output::Output::PreInvocation(
      raw::output::PreInvocationOutput {
        inject_steps: vec![raw::output::InjectStep::Error {
          error_message: raw::output::ErrorMessageBody {
            user_message: user_message.into(),
          },
        }],
        termination_behavior: Some(
          raw::output::PreTerminationBehavior::Terminate,
        ),
      },
    ))
  }

  /// Injects `Step`s and/or flow control after model invocation
  /// (`PostInvocation`).
  #[must_use]
  pub fn post_invocation(
    steps: Vec<Step>,
    behavior: Option<PostBehavior>,
  ) -> Self {
    let termination_behavior = behavior.map(|b| match b {
      PostBehavior::ForceContinue => {
        raw::output::PostTerminationBehavior::ForceContinue
      }
      PostBehavior::Terminate => {
        raw::output::PostTerminationBehavior::Terminate
      }
    });
    Self(raw::output::Output::PostInvocation(
      raw::output::PostInvocationOutput {
        inject_steps: into_raw_steps(steps),
        termination_behavior,
      },
    ))
  }

  /// Allows a `PreToolUse` call to proceed under default policy.
  #[must_use]
  pub fn pre_tool_allow() -> Self {
    pre_tool(raw::output::PreToolDecision::Allow, None)
  }

  /// Auto-approves a `PreToolUse` call when policy would otherwise prompt.
  #[must_use]
  pub fn pre_tool_auto_approve() -> Self {
    pre_tool(raw::output::PreToolDecision::AutoApprove, None)
  }

  /// Hard-denies a `PreToolUse` call with `reason`.
  #[must_use]
  pub fn pre_tool_deny(reason: impl Into<String>) -> Self {
    pre_tool(raw::output::PreToolDecision::Deny, Some(reason.into()))
  }

  /// Prompts the user for a `PreToolUse` call with `reason`.
  #[must_use]
  pub fn pre_tool_ask(reason: impl Into<String>) -> Self {
    pre_tool(raw::output::PreToolDecision::Ask, Some(reason.into()))
  }

  /// Always prompts the user for a `PreToolUse` call, ignoring cached grants.
  #[must_use]
  pub fn pre_tool_force_ask(reason: impl Into<String>) -> Self {
    pre_tool(raw::output::PreToolDecision::ForceAsk, Some(reason.into()))
  }

  /// Denies a `PreToolUse` call unless a prior grant exists.
  #[must_use]
  pub fn pre_tool_deny_unless_prior_grant(reason: impl Into<String>) -> Self {
    pre_tool(
      raw::output::PreToolDecision::DenyUnlessPriorGrant,
      Some(reason.into()),
    )
  }

  /// Empty `{}` response for `PostToolUse`.
  #[must_use]
  pub fn post_tool() -> Self {
    Self(raw::output::Output::PostToolUse(
      raw::output::PostToolUseOutput {},
    ))
  }

  /// Prevents `Stop` from terminating and injects `reason` into context.
  #[must_use]
  pub fn stop_continue(reason: impl Into<String>) -> Self {
    Self(raw::output::Output::Stop(raw::output::StopOutput {
      decision: raw::output::StopDecision::Continue,
      reason: Some(reason.into()),
    }))
  }
}

/// Builds a `PreToolUse` output with `decision` and optional `reason`.
fn pre_tool(
  decision: raw::output::PreToolDecision,
  reason: Option<String>,
) -> Output {
  Output(raw::output::Output::PreToolUse(
    raw::output::PreToolUseOutput {
      decision,
      reason,
      overwrite: None,
      permission_overrides: Vec::new(),
    },
  ))
}

/// Converts public `Step`s into private `raw::output::InjectStep`s.
fn into_raw_steps(steps: Vec<Step>) -> Vec<raw::output::InjectStep> {
  steps
    .into_iter()
    .map(|step| match step {
      Step::System { message, metadata } => raw::output::InjectStep::System {
        system_message: raw::output::SystemMessageBody {
          system_message: message,
          metadata,
        },
      },
      Step::User(user_message) => {
        raw::output::InjectStep::User { user_message }
      }
    })
    .collect()
}

/// Serializes an Antigravity `Output` into stdout JSON.
///
/// # Errors
///
/// Returns `Error` if serialization fails.
pub fn encode(output: &Output) -> Result<String, Error> {
  Ok(serde_json::to_string(output)?)
}
