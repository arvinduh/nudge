//! Claude Code hook JSON codecs.
//!
//! Translates Claude Code stdin payloads and safe event-scoped stdout
//! responses per <https://code.claude.com/docs/en/hooks>. Raw wire structs stay
//! private in `raw`.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod input;
pub mod output;
mod raw;
pub mod tool;

use serde_json;
use thiserror;

pub use input::{Event, SessionSource, decode};
pub use output::{Output, encode};
pub use tool::ToolCall;

/// Why a Claude Code payload could not be decoded or encoded.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] serde_json::Error);
