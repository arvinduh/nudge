//! Harness adapters for coding-agent hooks.
//!
//! Defines harness-agnostic `Payload`, `Event`, and `Response`, plus the
//! `Harness` trait bridged to `nudge-claude` and `nudge-antigravity` via
//! optional features (`claude` on by default, `antigravity` opt-in).

#![deny(clippy::print_stdout, clippy::print_stderr)]

mod adapt {
  //! Concrete `Harness` bridges enabled by Cargo features.

  #[cfg(feature = "antigravity")]
  pub mod antigravity;
  #[cfg(feature = "claude")]
  pub mod claude;
}
pub mod event;
pub mod harness;
pub mod response;

#[cfg(feature = "antigravity")]
pub use adapt::antigravity::Antigravity;
#[cfg(feature = "claude")]
pub use adapt::claude::Claude;
#[cfg(feature = "antigravity")]
pub use antigravity;
#[cfg(feature = "claude")]
pub use claude;
pub use event::{Event, Payload, ToolCall};
pub use harness::{Error, Harness, decode, encode, run};
pub use response::Response;
