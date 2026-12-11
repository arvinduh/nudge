//! `nudge hook`: turns one harness hook payload into a reply.
//!
//! Owns the lifetimes of decoded payload, session log, config, and check
//! report, composing pure primitives from `nudge` one step at a time. Always
//! exits 0 so a broken check never wedges a session.

use std::io;
use std::path;

use hooks;
use nudge::check;
use nudge::config;
use nudge::policy;
use nudge::session;
use tools;

use crate::cli;

/// Arguments for `nudge hook`.
#[derive(clap::Args)]
pub struct HookArgs {
  /// The harness that sent the payload.
  harness: cli::Harness,
}

impl HookArgs {
  /// Reads the payload on stdin and returns the harness reply (always clean
  /// exit).
  pub fn run(self) -> Result<cli::Output, cli::Error> {
    let json = io::read_to_string(io::stdin())?;
    Ok(match self.harness {
      cli::Harness::Claude => answer::<hooks::Claude>(&json),
      cli::Harness::Antigravity => answer::<hooks::Antigravity>(&json),
    })
  }
}

/// Encodes `H`'s reply to `json` for stdout. A person-only note that `H`
/// can't carry goes to stderr instead, so it is never dropped.
fn answer<H: hooks::Harness>(json: &str) -> cli::Output {
  let Some(response) = respond::<H>(json) else {
    return cli::Output::maybe_stdout(None);
  };
  let mut out =
    cli::Output::maybe_stdout(hooks::encode::<H>(&response).unwrap_or(None));
  if !H::SHOWS_USER_NOTE {
    out.stderr = response.user_note().map(str::to_owned);
  }
  out
}

/// Decodes `json` via `H` and decides a `Response`, or `None` for events
/// nudge does not act on, without reading `nudge.toml` for those.
fn respond<H: hooks::Harness>(json: &str) -> Option<hooks::Response> {
  let payload = match hooks::decode::<H>(json) {
    Ok(payload) => payload,
    Err(err) => {
      return Some(hooks::Response::warn(format!(
        "{}: unreadable hook payload: {err}",
        nudge::NAME
      )));
    }
  };
  match &payload.event {
    hooks::Event::PreTool(pre) => match &pre.tool {
      hooks::ToolCall::Shell { command } => Some(match load_or_warn() {
        Ok(cfg) => policy::deny_shell(&cfg, command, pre),
        Err(warn) => warn,
      }),
      _ => None,
    },
    hooks::Event::PostTool(post) if post.error.is_none() => match &post.tool {
      hooks::ToolCall::Edit { file } => Some(handle_edit(&payload, post, file)),
      _ => None,
    },
    hooks::Event::Stop(stop) => handle_stop(&payload, stop),
    _ => None,
  }
}

/// Records the edit, loads config, runs formatters, and builds a `PostTool`
/// reply.
fn handle_edit(
  payload: &hooks::Payload,
  post: &hooks::event::PostTool,
  file: &path::Path,
) -> hooks::Response {
  let files = [payload.cwd.join(file)];
  let mut warnings = Vec::new();
  if let Some(log) = payload.session.as_deref().and_then(session::Log::new)
    && let Err(err) = log.record(&files)
  {
    warnings.push(format!("cannot remember edits: {err}"));
  }
  let cfg = match load_or_warn() {
    Ok(cfg) => cfg,
    Err(warn) => return warn,
  };
  let report = check::run(&cfg, tools::Action::Format, &files, &payload.cwd);
  policy::answer_format(&report, &payload.cwd, post, &warnings)
}

/// Checks session edits on `Stop`, returning `None` immediately when nothing
/// was edited.
fn handle_stop(
  payload: &hooks::Payload,
  stop: &hooks::event::Stop,
) -> Option<hooks::Response> {
  let log = payload.session.as_deref().and_then(session::Log::new)?;
  if !log.exists() {
    return None;
  }
  let files = log.files();
  if files.is_empty() {
    log.clear();
    return None;
  }
  let cfg = match load_or_warn() {
    Ok(cfg) => cfg,
    Err(warn) => return Some(warn),
  };
  let report = check::run(&cfg, tools::Action::Check, &files, &payload.cwd);
  // Only a clean stop forgets the edits; one let through on retry with
  // problems left keeps them, so the next stop checks them again.
  if !report.has_problems() {
    log.clear();
  }
  Some(policy::answer_stop(&report, &payload.cwd, stop))
}

/// Loads `nudge.toml`, turning invalid config into a user-only warning so
/// hooks never wedge a session.
fn load_or_warn() -> Result<config::Config, hooks::Response> {
  cli::load_config().map_err(|err| {
    hooks::Response::warn(format!("{}: checks skipped: {err}", nudge::NAME))
  })
}
