//! Pure policy functions mapping config and check reports to hook responses.
//!
//! Before a shell command: refuse if `[[deny]]` matches. After an edit: turn
//! formatter problems into a post-tool note and missing-tool notices into a
//! user warning. At stop: block once on check problems, then warn the user if
//! problems remain on retry. Orchestration and session state stay in the caller.

use std::path;

use hooks;

use crate::check;
use crate::config;

/// Refuses `pre` when `command` matches a `[[deny]]` rule in `config`, with
/// `warnings` for the person either way.
#[must_use]
pub fn deny_shell(
  config: &config::Config,
  command: &str,
  pre: &hooks::event::PreTool,
  warnings: &[String],
) -> hooks::Response {
  let response = match config.deny_reason(command) {
    Some(reason) => pre.refuse(reason),
    None => pre.pass(),
  };
  with_warnings(response, warnings)
}

/// Converts a format `report` (and optional caller warnings, such as session log
/// errors) into a `PostTool` response.
#[must_use]
pub fn answer_format(
  report: &check::Report,
  cwd: &path::Path,
  post: &hooks::event::PostTool,
  extra_warnings: &[String],
) -> hooks::Response {
  let response = match report.problems(cwd) {
    Some(text) => post.note(format!("Formatting failed:\n{text}")),
    None => post.pass(),
  };
  let mut warnings = extra_warnings.to_vec();
  warnings.extend(report.warnings());
  with_warnings(response, &warnings)
}

/// Converts a stop `report` (and caller warnings, such as ignored config keys)
/// into a `Stop` response, letting the agent stop on retry with a user-only
/// warning.
#[must_use]
pub fn answer_stop(
  report: &check::Report,
  cwd: &path::Path,
  stop: &hooks::event::Stop,
  extra_warnings: &[String],
) -> hooks::Response {
  let mut warnings = extra_warnings.to_vec();
  let response = match report.problems(cwd) {
    Some(problems) if stop.retry => {
      warnings.push(format!(
        "checks still fail; letting the agent stop:\n{problems}"
      ));
      stop.pass()
    }
    Some(problems) => stop.refuse(format!(
      "Checks found problems in the files you changed. Fix them before you \
       finish:\n{problems}"
    )),
    None => stop.pass(),
  };
  warnings.extend(report.warnings());
  with_warnings(response, &warnings)
}

/// Attaches a combined person-only warning to `response` when `lines` is
/// non-empty.
fn with_warnings(
  response: hooks::Response,
  lines: &[String],
) -> hooks::Response {
  if lines.is_empty() {
    response
  } else {
    response.with_user_note(format!("{}: {}", crate::NAME, lines.join("\n")))
  }
}
