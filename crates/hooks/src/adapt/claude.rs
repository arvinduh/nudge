//! Bridge from `nudge-claude` safe types to `harness::Harness`.

use std::path;

use claude;

use crate::event;
use crate::harness;
use crate::response;

/// Claude Code: the CLI, the desktop app, and the IDE extensions.
pub struct Claude;

impl harness::Harness for Claude {
  type Input = claude::Event;
  type Output = claude::Output;

  fn to_payload(input: Self::Input) -> event::Payload {
    let (session, cwd) = match input.common() {
      Some(common) => (
        (!common.session_id.is_empty()).then(|| common.session_id.clone()),
        common.cwd.clone(),
      ),
      None => (None, path::PathBuf::new()),
    };
    let neutral = match input {
      claude::Event::SessionStart(start) => {
        event::Event::SessionStart(event::SessionStart { model: start.model })
      }
      claude::Event::UserPromptSubmit(prompt) => {
        event::Event::PrePrompt(event::PrePrompt {
          prompt: (!prompt.prompt.is_empty()).then_some(prompt.prompt),
        })
      }
      claude::Event::PreToolUse(pre) => event::Event::PreTool(event::PreTool {
        tool: normalize_tool(pre.tool),
      }),
      claude::Event::PostToolUse(post) => {
        event::Event::PostTool(event::PostTool {
          tool: normalize_tool(post.tool),
          error: None,
        })
      }
      claude::Event::PostToolUseFailure(fail) => {
        event::Event::PostTool(event::PostTool {
          tool: normalize_tool(fail.tool),
          error: Some(fail.error),
        })
      }
      claude::Event::Stop(stop) => event::Event::Stop(event::Stop {
        retry: stop.stop_hook_active,
      }),
      _ => event::Event::Other,
    };
    event::Payload {
      session,
      cwd,
      event: neutral,
    }
  }

  fn from_response(response: &response::Response) -> Option<Self::Output> {
    let mut out = match response.kind() {
      response::ResponseKind::SessionStart {
        agent_note: Some(note),
      } => claude::Output::session_start_context(note),
      response::ResponseKind::PrePrompt {
        agent_note: Some(note),
      } => claude::Output::prompt_context(note),
      response::ResponseKind::PreTool {
        refuse: Some(reason),
        agent_note,
      } => claude::Output::pre_tool_deny(reason, agent_note.as_deref()),
      response::ResponseKind::PreTool {
        refuse: None,
        agent_note: Some(note),
      } => claude::Output::pre_tool_context(note),
      response::ResponseKind::PostTool {
        failed: true,
        agent_note: Some(note),
      } => claude::Output::post_tool_failure_context(note),
      response::ResponseKind::PostTool {
        failed: false,
        agent_note: Some(note),
      } => claude::Output::post_tool_context(note),
      response::ResponseKind::Stop {
        refuse: Some(reason),
      } => claude::Output::stop_block(reason),
      _ => claude::Output::default(),
    };
    if let Some(msg) = response.user_note() {
      out = out.with_system_message(msg);
    }
    (!out.is_empty()).then_some(out)
  }
}

/// Maps a Claude `ToolCall` into a portable `event::ToolCall`.
fn normalize_tool(tool: claude::ToolCall) -> event::ToolCall {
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
    claude::ToolCall::Read(read) => event::ToolCall::Read {
      file: read.file_path,
    },
    claude::ToolCall::Other { name, .. } => event::ToolCall::Other { name },
    _ => event::ToolCall::Other {
      name: String::new(),
    },
  }
}
