//! Bridge from `nudge-antigravity` safe types to `harness::Harness`.

use std::path;

use antigravity;

use crate::event;
use crate::harness;
use crate::response;

/// Antigravity: the `agy` CLI and the IDE.
pub struct Antigravity;

impl harness::Harness for Antigravity {
  type Input = antigravity::Event;
  type Output = antigravity::Output;

  /// Antigravity's tool and stop replies have no person-only message field;
  /// only injected steps (`errorMessage`) reach the person.
  const SHOWS_USER_NOTE: bool = false;

  fn to_payload(input: Self::Input) -> event::Payload {
    let (session, cwd) = match input.common() {
      Some(common) => (
        (!common.conversation_id.is_empty())
          .then(|| common.conversation_id.clone()),
        common.resolved_cwd(),
      ),
      None => (None, path::PathBuf::new()),
    };
    let neutral = match input {
      antigravity::Event::SessionStart(start) => {
        let model = (!start.common.model_name.is_empty())
          .then_some(start.common.model_name);
        event::Event::SessionStart(event::SessionStart { model })
      }
      antigravity::Event::PreInvocation(inv) => {
        let prompt = (!inv.common.last_user_input.is_empty())
          .then_some(inv.common.last_user_input);
        event::Event::PrePrompt(event::PrePrompt { prompt })
      }
      antigravity::Event::PreToolUse(pre) => {
        event::Event::PreTool(event::PreTool {
          tool: normalize_tool(pre.tool_call.tool),
        })
      }
      antigravity::Event::PostToolUse(post) => {
        let error = post.error.filter(|msg| !msg.is_empty());
        event::Event::PostTool(event::PostTool {
          tool: normalize_tool(post.tool_call.tool),
          error,
        })
      }
      antigravity::Event::Stop(stop) => event::Event::Stop(event::Stop {
        retry: stop.continuation_active,
      }),
      _ => event::Event::Other,
    };
    event::Payload {
      session,
      cwd,
      event: neutral,
    }
  }

  /// Returns `None` unless denying a tool, blocking a stop, or injecting a
  /// session/invocation note, so Antigravity's own permission flow decides.
  fn from_response(response: &response::Response) -> Option<Self::Output> {
    match response.kind() {
      response::ResponseKind::SessionStart {
        agent_note: Some(note),
      } => Some(antigravity::Output::session_start_note(note)),
      response::ResponseKind::PrePrompt {
        agent_note: Some(note),
      } => Some(antigravity::Output::pre_invocation_note(note)),
      response::ResponseKind::PreTool {
        refuse: Some(reason),
        ..
      } => Some(antigravity::Output::pre_tool_deny(reason)),
      response::ResponseKind::Stop {
        refuse: Some(reason),
      } => Some(antigravity::Output::stop_continue(reason)),
      _ => None,
    }
  }
}

/// Maps an Antigravity `Tool` into a portable `event::ToolCall`.
fn normalize_tool(tool: antigravity::Tool) -> event::ToolCall {
  if let Some(command) = tool.as_shell() {
    return event::ToolCall::Shell {
      command: command.to_owned(),
    };
  }
  if let Some(file) = tool.edited_file() {
    return event::ToolCall::Edit {
      file: file.to_owned(),
    };
  }
  match tool {
    antigravity::Tool::ReadFile(file) => {
      event::ToolCall::Read { file: file.path }
    }
    antigravity::Tool::Other { name, .. } => event::ToolCall::Other { name },
    _ => event::ToolCall::Other {
      name: String::new(),
    },
  }
}
