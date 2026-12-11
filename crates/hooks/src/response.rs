//! Harness-agnostic hook responses scoped by event kind.

/// Event-scoped payload carried inside `Response`, readable by `Harness`
/// implementations and constructible only through event methods.
#[derive(Debug)]
#[non_exhaustive]
pub enum ResponseKind {
  /// Proceed with no event-specific output.
  Pass,
  /// Decision for `SessionStart`.
  SessionStart {
    /// Non-blocking context for the agent.
    agent_note: Option<String>,
  },
  /// Decision for `PrePrompt`.
  PrePrompt {
    /// Non-blocking context for the agent.
    agent_note: Option<String>,
  },
  /// Decision for `PreTool`.
  PreTool {
    /// Denial reason, when refusing the tool call.
    refuse: Option<String>,
    /// Non-blocking context for the agent.
    agent_note: Option<String>,
  },
  /// Decision for `PostTool`.
  PostTool {
    /// Whether the tool failed (`PostToolUseFailure` on Claude).
    failed: bool,
    /// Non-blocking context for the agent.
    agent_note: Option<String>,
  },
  /// Decision for `Stop`.
  Stop {
    /// Block reason, when refusing to stop.
    refuse: Option<String>,
  },
}

/// A harness-agnostic hook response.
///
/// Inner `kind` is private to construct so `PostTool` cannot refuse and
/// `Stop` cannot attach `agent_note` inside event handlers.
#[derive(Debug)]
pub struct Response {
  /// Event-scoped decision payload.
  kind: ResponseKind,
  /// Person-only warning, independent of `kind`.
  user_note: Option<String>,
}

impl Response {
  /// Builds a `Response` from an event-scoped `kind`.
  pub(crate) fn with_kind(kind: ResponseKind) -> Self {
    Self {
      kind,
      user_note: None,
    }
  }

  /// A silent pass response with no messages.
  #[must_use]
  pub fn pass() -> Self {
    Self::with_kind(ResponseKind::Pass)
  }

  /// A pass response carrying only a person-only warning.
  #[must_use]
  pub fn warn(user_note: impl Into<String>) -> Self {
    Self::pass().with_user_note(user_note)
  }

  /// Attaches a person-only warning to this response.
  #[must_use]
  pub fn with_user_note(mut self, user_note: impl Into<String>) -> Self {
    self.user_note = Some(user_note.into());
    self
  }

  /// The event-scoped decision payload.
  #[must_use]
  pub fn kind(&self) -> &ResponseKind {
    &self.kind
  }

  /// The person-only warning, if one was attached.
  #[must_use]
  pub fn user_note(&self) -> Option<&str> {
    self.user_note.as_deref()
  }
}
