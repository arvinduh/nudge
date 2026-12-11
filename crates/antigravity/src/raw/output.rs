//! Raw wire serialization models for Antigravity stdout JSON responses.

use serde;
use serde_json;

/// Output payload for `SessionStart`.
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartOutput {
  /// Steps to inject at the start of the conversation trajectory.
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub inject_steps: Vec<InjectStep>,
}

/// Decision value for `PreToolUseOutput`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PreToolDecision {
  /// Allows the tool call, delegating to the next hook or default policy.
  Allow,
  /// Automatically approves the tool call when policy would prompt.
  AutoApprove,
  /// Hard blocks execution immediately.
  Deny,
  /// Prompts the user for approval, respecting Always Allow settings.
  Ask,
  /// Always prompts the user, ignoring cached permissions.
  ForceAsk,
  /// Denies unless the resource was previously approved in a prior grant.
  DenyUnlessPriorGrant,
}

/// Output payload for `PreToolUse`.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolUseOutput {
  /// Controls how the tool call is gated.
  pub decision: PreToolDecision,
  /// Explanation shown to the agent or user.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
  /// Replacement arguments merged into `toolCall.args`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub overwrite: Option<serde_json::Map<String, serde_json::Value>>,
  /// Resource strings overriding default tool permissions.
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub permission_overrides: Vec<String>,
}

/// Output payload for `PostToolUse` (always `{}`).
#[derive(Debug, Default, serde::Serialize)]
pub struct PostToolUseOutput {}

/// `terminationBehavior` for `PreInvocation`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PreTerminationBehavior {
  /// Stops execution before calling the model.
  Terminate,
}

/// Output payload for `PreInvocation`.
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreInvocationOutput {
  /// Steps to inject before the model is called.
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub inject_steps: Vec<InjectStep>,
  /// Optional flow control before calling the model.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub termination_behavior: Option<PreTerminationBehavior>,
}

/// `terminationBehavior` for `PostInvocation`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PostTerminationBehavior {
  /// Forces the execution loop to continue.
  ForceContinue,
  /// Forces the execution loop to terminate.
  Terminate,
}

/// Output payload for `PostInvocation`.
#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInvocationOutput {
  /// Steps to inject after the invocation completes.
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub inject_steps: Vec<InjectStep>,
  /// Optional flow control after injection.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub termination_behavior: Option<PostTerminationBehavior>,
}

/// Decision value for `StopOutput`.
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StopDecision {
  /// Prevents the agent from stopping and re-enters the execution loop.
  Continue,
}

/// Output payload for `Stop`.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopOutput {
  /// Set to `Continue` to prevent stopping.
  pub decision: StopDecision,
  /// System message injected when `decision` is `Continue`.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
}

/// One step injected via `injectSteps` (`SessionStart`, `PreInvocation`,
/// `PostInvocation`).
#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum InjectStep {
  /// An out-of-band system instruction for the agent.
  System {
    /// System message wrapper (`{"systemMessage": {"systemMessage": ...}}`).
    #[serde(rename = "systemMessage")]
    system_message: SystemMessageBody,
  },
  /// A user message added to the trajectory.
  User {
    /// Prompt text.
    #[serde(rename = "userMessage")]
    user_message: String,
  },
  /// An error message displayed without sending to the model.
  Error {
    /// Error message wrapper (`{"errorMessage": {"userMessage": ...}}`).
    #[serde(rename = "errorMessage")]
    error_message: ErrorMessageBody,
  },
}

/// Inner body for `InjectStep::SystemMessage`.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMessageBody {
  /// System instruction text.
  pub system_message: String,
  /// Optional metadata object.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub metadata: Option<serde_json::Value>,
}

/// Inner body for `InjectStep::ErrorMessage`.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorMessageBody {
  /// Message displayed to the user.
  pub user_message: String,
}

/// Unified raw output enum covering every Antigravity hook response shape.
#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum Output {
  /// Response for `SessionStart`.
  SessionStart(SessionStartOutput),
  /// Response for `PreToolUse`.
  PreToolUse(PreToolUseOutput),
  /// Response for `PostToolUse`.
  PostToolUse(PostToolUseOutput),
  /// Response for `PreInvocation`.
  PreInvocation(PreInvocationOutput),
  /// Response for `PostInvocation`.
  PostInvocation(PostInvocationOutput),
  /// Response for `Stop`.
  Stop(StopOutput),
}
