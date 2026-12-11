//! `nudge hooks`: returns the settings snippet that registers nudge.

use serde_json;

use crate::cli;

/// Seconds the Antigravity stop hook may take, since it runs every checker.
const ANTIGRAVITY_STOP_TIMEOUT: u32 = 300;

/// Arguments for `nudge hooks`.
#[derive(clap::Args)]
pub struct HooksArgs {
  /// The harness to register with.
  harness: cli::Harness,
}

impl HooksArgs {
  /// Builds the registration snippet as pretty JSON.
  pub fn run(self) -> cli::Output {
    let config = match self.harness {
      cli::Harness::Claude => claude_snippet(&hook_command("claude")),
      cli::Harness::Antigravity => {
        antigravity_snippet(&hook_command("antigravity"))
      }
    };
    let text = serde_json::to_string_pretty(&config)
      .unwrap_or_else(|_| config.to_string());
    cli::Output::stdout(text)
  }
}

/// The command line that invokes `nudge hook <name>`.
fn hook_command(name: &str) -> String {
  format!("{} hook {name}", env!("CARGO_BIN_NAME"))
}

/// Claude Code `settings.json` snippet registering `command`.
fn claude_snippet(command: &str) -> serde_json::Value {
  let hooks = serde_json::json!([{ "type": "command", "command": command }]);
  serde_json::json!({
    "hooks": {
      "PreToolUse": [{ "matcher": "Bash", "hooks": hooks }],
      "PostToolUse": [{ "matcher": "Write|Edit", "hooks": hooks }],
      "Stop": [{ "hooks": hooks }],
    }
  })
}

/// Antigravity `hooks.json` snippet registering `command`.
fn antigravity_snippet(command: &str) -> serde_json::Value {
  let hook = serde_json::json!({ "type": "command", "command": command });
  serde_json::json!({
    env!("CARGO_BIN_NAME"): {
      "PreToolUse": [{ "matcher": "run_command", "hooks": [hook] }],
      "PostToolUse": [{
        "matcher": "write_file|edit_file",
        "hooks": [hook],
      }],
      "Stop": [{
        "type": "command",
        "command": command,
        "timeout": ANTIGRAVITY_STOP_TIMEOUT,
      }],
    }
  })
}
