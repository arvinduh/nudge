//! Antigravity hook JSON codecs.
//!
//! Translates Antigravity stdin payloads and safe event-scoped stdout
//! responses per <https://antigravity.google/docs/hooks>. Raw wire structs stay
//! private in `raw`.

#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod input;
pub mod output;
mod raw;
pub mod tool;

use serde_json;
use thiserror;

pub use input::{Event, decode};
pub use output::{Output, encode};
pub use tool::{Tool, ToolCall};

/// Why an Antigravity payload could not be decoded or encoded.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] serde_json::Error);
