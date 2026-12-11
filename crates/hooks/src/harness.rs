//! The `Harness` trait and JSON entrypoints (`decode`, `encode`, `run`).

use serde;
use serde_json;
use thiserror;

use crate::event;
use crate::response;

/// Why a hook payload could not be decoded or a response could not be encoded.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] serde_json::Error);

/// A translator between one agent's native `serde` types and the portable
/// `Payload` / `Response` IR.
///
/// `decode_raw` and `encode_raw` are implemented automatically for any JSON
/// harness whose `Input` and `Output` derive `serde`.
pub trait Harness {
  /// Native stdin payload type for this harness.
  type Input: serde::de::DeserializeOwned;
  /// Native stdout payload type for this harness.
  type Output: serde::Serialize;

  /// Whether `Self::Output` can carry `Response::user_note`. When it can't,
  /// the caller shows the note another way (stderr), so a warning is never
  /// dropped silently.
  const SHOWS_USER_NOTE: bool = true;

  /// Deserializes raw JSON from stdin into `Self::Input`.
  ///
  /// # Errors
  ///
  /// Returns `Error` when `json` is malformed or lacks required fields.
  fn decode_raw(json: &str) -> Result<Self::Input, Error> {
    Ok(serde_json::from_str(json)?)
  }

  /// Serializes `Self::Output` into stdout JSON.
  ///
  /// # Errors
  ///
  /// Returns `Error` if JSON serialization fails.
  fn encode_raw(output: &Self::Output) -> Result<String, Error> {
    Ok(serde_json::to_string(output)?)
  }

  /// Converts a decoded native `Input` into a portable `Payload`.
  fn to_payload(input: Self::Input) -> event::Payload;

  /// Converts a portable `Response` into `Self::Output`, or `None` when
  /// nothing should be printed.
  fn from_response(response: &response::Response) -> Option<Self::Output>;
}

/// Decodes `json` via `H::decode_raw` and normalizes it into a `Payload`.
///
/// # Errors
///
/// Propagates any JSON decode `Error`.
pub fn decode<H: Harness>(json: &str) -> Result<event::Payload, Error> {
  Ok(H::to_payload(H::decode_raw(json)?))
}

/// Converts `response` via `H::from_response` and serializes it when
/// `Some(output)`.
///
/// # Errors
///
/// Propagates any JSON serialization `Error`.
pub fn encode<H: Harness>(
  response: &response::Response,
) -> Result<Option<String>, Error> {
  H::from_response(response)
    .as_ref()
    .map(H::encode_raw)
    .transpose()
}

/// Decodes `json`, passes the normalized `Payload` to `decide`, and encodes
/// the resulting `Response`.
///
/// # Errors
///
/// Propagates any JSON decode or encode `Error`.
pub fn run<H: Harness>(
  json: &str,
  decide: impl FnOnce(&event::Payload) -> response::Response,
) -> Result<Option<String>, Error> {
  let payload = decode::<H>(json)?;
  encode::<H>(&decide(&payload))
}
