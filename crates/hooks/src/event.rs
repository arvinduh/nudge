//! Portable hook input payloads and event types.
//!
//! Defines `Payload`, `Event`, `ToolCall`, and the concrete event structs
//! whose methods build scoped `Response` values.

use std::path;

use crate::response;

/// A parsed hook invocation, independent of the originating harness.
#[derive(Debug)]
pub struct Payload {
  /// The harness's session id, or `None` when absent or empty.
  pub session: Option<String>,
  /// The session's working directory.
  pub cwd: path::PathBuf,
  /// What the agent is doing.
  pub event: Event,
}

impl Payload {
  /// A minimal `Payload` with `Event::Other`, for unrecognized events.
  #[must_use]
  pub fn other() -> Self {
    Self {
      session: None,
      cwd: path::PathBuf::new(),
      event: Event::Other,
    }
  }
}

/// What the agent is about to do, or just did.
#[derive(Debug)]
#[non_exhaustive]
pub enum Event {
  /// A conversation session started or resumed.
  SessionStart(SessionStart),
  /// A prompt or model turn is about to be processed.
  PrePrompt(PrePrompt),
  /// A tool call is about to execute.
  PreTool(PreTool),
  /// A tool call just completed (or failed, when `error` is `Some`).
  PostTool(PostTool),
  /// The agent is about to end its turn.
  Stop(Stop),
  /// Any agent-exclusive or unrecognized hook event.
  Other,
}

/// A normalized tool call shared across harnesses.
#[derive(Debug)]
#[non_exhaustive]
pub enum ToolCall {
  /// Shell command execution (`Bash` / `PowerShell` / `run_command`).
  Shell {
    /// Raw command line string.
    command: String,
  },
  /// File creation or edit (`Write` / `Edit` / `NotebookEdit` /
  /// `write_file` / `edit_file`).
  Edit {
    /// Affected file path.
    file: path::PathBuf,
  },
  /// File read (`Read` / `read_file`).
  Read {
    /// Target file path.
    file: path::PathBuf,
  },
  /// Any other built-in or MCP tool.
  Other {
    /// Verbatim tool name.
    name: String,
  },
}

/// A session start or resume event.
#[derive(Debug)]
pub struct SessionStart {
  /// Active model identifier, if reported.
  pub model: Option<String>,
}

impl SessionStart {
  /// Returns a silent pass at session start.
  #[must_use]
  pub fn pass(&self) -> response::Response {
    response::Response::with_kind(response::ResponseKind::SessionStart {
      agent_note: None,
    })
  }

  /// Returns a session-start reply injecting `agent_note` into agent context.
  #[must_use]
  pub fn note(&self, agent_note: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::SessionStart {
      agent_note: Some(agent_note.into()),
    })
  }
}

/// A prompt or model invocation before execution.
#[derive(Debug)]
pub struct PrePrompt {
  /// Prompt text, when supplied.
  pub prompt: Option<String>,
}

impl PrePrompt {
  /// Returns a silent pass before the prompt runs.
  #[must_use]
  pub fn pass(&self) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PrePrompt {
      agent_note: None,
    })
  }

  /// Returns a pre-prompt reply injecting `agent_note` into agent context.
  #[must_use]
  pub fn note(&self, agent_note: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PrePrompt {
      agent_note: Some(agent_note.into()),
    })
  }
}

/// A tool call before execution.
#[derive(Debug)]
pub struct PreTool {
  /// Normalized tool call.
  pub tool: ToolCall,
}

impl PreTool {
  /// Returns a silent pass so the tool proceeds normally.
  #[must_use]
  pub fn pass(&self) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PreTool {
      refuse: None,
      agent_note: None,
    })
  }

  /// Returns a denial of the tool call with `reason`.
  #[must_use]
  pub fn refuse(&self, reason: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PreTool {
      refuse: Some(reason.into()),
      agent_note: None,
    })
  }

  /// Returns a pass with non-blocking `agent_note` context.
  #[must_use]
  pub fn note(&self, agent_note: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PreTool {
      refuse: None,
      agent_note: Some(agent_note.into()),
    })
  }
}

/// A tool call after completion or failure.
#[derive(Debug)]
pub struct PostTool {
  /// Normalized tool call.
  pub tool: ToolCall,
  /// Error description when the tool failed, or `None` on success.
  pub error: Option<String>,
}

impl PostTool {
  /// Returns a silent pass after a tool call.
  #[must_use]
  pub fn pass(&self) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PostTool {
      failed: self.error.is_some(),
      agent_note: None,
    })
  }

  /// Returns a post-tool reply adding `agent_note` to agent context.
  #[must_use]
  pub fn note(&self, agent_note: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::PostTool {
      failed: self.error.is_some(),
      agent_note: Some(agent_note.into()),
    })
  }
}

/// An agent attempt to end its turn.
#[derive(Debug)]
pub struct Stop {
  /// True when a hook already refused a stop in this turn.
  pub retry: bool,
}

impl Stop {
  /// Returns a silent pass so the agent stops.
  #[must_use]
  pub fn pass(&self) -> response::Response {
    response::Response::with_kind(response::ResponseKind::Stop { refuse: None })
  }

  /// Returns a refusal to stop with `reason`.
  #[must_use]
  pub fn refuse(&self, reason: impl Into<String>) -> response::Response {
    response::Response::with_kind(response::ResponseKind::Stop {
      refuse: Some(reason.into()),
    })
  }
}
