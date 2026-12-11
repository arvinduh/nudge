//! Typed Claude Code `tool_name` / `tool_input` parameters and accessors.

use std::path;

use serde;
use serde_json;

/// A tool call deserialized from `tool_name` and `tool_input`.
#[derive(Debug)]
pub enum ToolCall {
  /// `Bash` shell command.
  Bash(ShellInput),
  /// `PowerShell` command.
  PowerShell(ShellInput),
  /// `Write` file creation or overwrite.
  Write(WriteInput),
  /// `Edit` string replacement.
  Edit(EditInput),
  /// `NotebookEdit` notebook cell edit.
  NotebookEdit(NotebookEditInput),
  /// `Read` file read.
  Read(ReadInput),
  /// Any other built-in or MCP tool.
  Other {
    /// Verbatim tool name.
    name: String,
    /// Raw `tool_input` value.
    input: serde_json::Value,
  },
}

impl ToolCall {
  /// The command line when this call is `Bash` or `PowerShell`.
  #[must_use]
  pub fn as_shell(&self) -> Option<&str> {
    match self {
      Self::Bash(shell) | Self::PowerShell(shell) => Some(&shell.command),
      _ => None,
    }
  }

  /// The edited or written file path when this call is `Write`, `Edit`, or
  /// `NotebookEdit` (and the path is non-empty).
  #[must_use]
  pub fn edited_file(&self) -> Option<&path::Path> {
    let path = match self {
      Self::Write(write) => &write.file_path,
      Self::Edit(edit) => &edit.file_path,
      Self::NotebookEdit(nb) => &nb.notebook_path,
      _ => return None,
    };
    (!path.as_os_str().is_empty()).then_some(path.as_path())
  }
}

/// Input for `Bash` and `PowerShell`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct ShellInput {
  /// Shell command line.
  pub command: String,
  /// Optional description of the command.
  pub description: Option<String>,
  /// Optional timeout in milliseconds.
  pub timeout: Option<u64>,
  /// Whether the command runs in the background.
  pub run_in_background: Option<bool>,
}

/// Input for `Write`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct WriteInput {
  /// Target file path.
  pub file_path: path::PathBuf,
  /// Content to write.
  pub content: String,
}

/// Input for `Edit`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct EditInput {
  /// Target file path.
  pub file_path: path::PathBuf,
  /// Text to find and replace.
  pub old_string: String,
  /// Replacement text.
  pub new_string: String,
  /// Whether to replace all occurrences.
  pub replace_all: Option<bool>,
}

/// Input for `NotebookEdit`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct NotebookEditInput {
  /// Target notebook path.
  pub notebook_path: path::PathBuf,
  /// Replacement cell source.
  pub new_source: String,
  /// Optional cell identifier.
  pub cell_id: Option<String>,
  /// Optional edit mode (`"replace"`, `"insert"`, `"delete"`).
  pub edit_mode: Option<String>,
}

/// Input for `Read`.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct ReadInput {
  /// Target file path.
  pub file_path: path::PathBuf,
  /// Optional starting line number.
  pub offset: Option<u64>,
  /// Optional maximum line count.
  pub limit: Option<u64>,
}

/// Raw `tool_name` / `tool_input` pair prior to mapping into `ToolCall`.
#[derive(Default, serde::Deserialize)]
struct RawTool {
  /// Tool name.
  #[serde(default)]
  tool_name: String,
  /// Tool parameters.
  #[serde(default)]
  tool_input: serde_json::Value,
}

impl<'de> serde::Deserialize<'de> for ToolCall {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    let raw = RawTool::deserialize(deserializer)?;
    let call = match raw.tool_name.as_str() {
      "Bash" => Self::Bash(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      "PowerShell" => Self::PowerShell(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      "Write" => Self::Write(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      "Edit" => Self::Edit(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      "NotebookEdit" => Self::NotebookEdit(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      "Read" => Self::Read(
        serde_json::from_value(raw.tool_input)
          .map_err(serde::de::Error::custom)?,
      ),
      _ => Self::Other {
        name: raw.tool_name,
        input: raw.tool_input,
      },
    };
    Ok(call)
  }
}
