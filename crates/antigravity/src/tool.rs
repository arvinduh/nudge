//! Typed Antigravity `toolCall` arguments and normalized accessors.

use std::path;

use serde;
use serde_json;

/// A tool call inside `PreToolUse` or `PostToolUse`.
#[derive(Debug)]
pub struct ToolCall {
  /// Tool call ID shared between `PreToolUse` and `PostToolUse`.
  pub id: String,
  /// Typed tool variant and arguments.
  pub tool: Tool,
}

/// Concrete tool calls and their typed arguments.
#[derive(Debug)]
pub enum Tool {
  /// `run_command`: execute a shell command.
  RunCommand(RunCommandArgs),
  /// `write_file`: create, overwrite, or append to a file.
  WriteFile(WriteFileArgs),
  /// `edit_file`: replace text in an existing file.
  EditFile(EditFileArgs),
  /// `read_file`: read file contents.
  ReadFile(ReadFileArgs),
  /// Any other built-in, MCP, or browser tool.
  Other {
    /// Verbatim tool name.
    name: String,
    /// Raw JSON arguments.
    args: serde_json::Value,
  },
}

impl Tool {
  /// The command line when this call is `run_command`.
  #[must_use]
  pub fn as_shell(&self) -> Option<&str> {
    match self {
      Self::RunCommand(cmd) => Some(&cmd.command_line),
      _ => None,
    }
  }

  /// The edited or written file path when this call is `write_file` or
  /// `edit_file` (and the path is non-empty).
  #[must_use]
  pub fn edited_file(&self) -> Option<&path::Path> {
    let path = match self {
      Self::WriteFile(file) => &file.path,
      Self::EditFile(file) => &file.path,
      _ => return None,
    };
    (!path.as_os_str().is_empty()).then_some(path.as_path())
  }
}

/// Arguments for `run_command`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct RunCommandArgs {
  /// Exact command line string.
  pub command_line: String,
  /// Milliseconds to wait before backgrounding.
  pub wait_ms_before_async: Option<u64>,
  /// Whether the command is a daemon process.
  pub is_daemon: Option<bool>,
  /// Whether the command runs outside the sandbox.
  pub bypass_sandbox: Option<bool>,
  /// Notification timeout in seconds.
  pub notification_timeout_seconds: Option<u64>,
  /// Short operational summary (`toolSummary` in JSON).
  #[serde(rename = "toolSummary")]
  pub tool_summary: Option<String>,
}

/// Arguments for `write_file`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct WriteFileArgs {
  /// Target file path.
  pub path: path::PathBuf,
  /// Full file contents.
  pub content: String,
  /// Whether to overwrite an existing file.
  pub overwrite: Option<bool>,
  /// Whether to append to an existing file.
  pub append: Option<bool>,
}

/// Arguments for `edit_file`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct EditFileArgs {
  /// Target file path.
  pub path: path::PathBuf,
  /// Exact target text to replace.
  pub target: Option<String>,
  /// Replacement text.
  pub replacement: Option<String>,
}

/// Arguments for `read_file`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct ReadFileArgs {
  /// Target file path.
  pub path: path::PathBuf,
  /// Optional 1-based start line.
  pub start_line: Option<u64>,
  /// Optional 1-based end line.
  pub end_line: Option<u64>,
  /// Optional byte offset.
  pub byte_offset: Option<u64>,
}

/// Raw wire shape of `toolCall` before mapping to `Tool`.
#[derive(Default, serde::Deserialize)]
struct RawToolCall {
  /// Tool call id.
  #[serde(default)]
  id: String,
  /// Tool name.
  #[serde(default)]
  name: String,
  /// Raw tool arguments.
  #[serde(default)]
  args: serde_json::Value,
}

impl<'de> serde::Deserialize<'de> for ToolCall {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    let raw = RawToolCall::deserialize(deserializer)?;
    let tool = match raw.name.as_str() {
      "run_command" => Tool::RunCommand(
        serde_json::from_value(raw.args).map_err(serde::de::Error::custom)?,
      ),
      "write_file" => Tool::WriteFile(
        serde_json::from_value(raw.args).map_err(serde::de::Error::custom)?,
      ),
      "edit_file" => Tool::EditFile(
        serde_json::from_value(raw.args).map_err(serde::de::Error::custom)?,
      ),
      "read_file" => Tool::ReadFile(
        serde_json::from_value(raw.args).map_err(serde::de::Error::custom)?,
      ),
      _ => Tool::Other {
        name: raw.name,
        args: raw.args,
      },
    };
    Ok(Self { id: raw.id, tool })
  }
}
