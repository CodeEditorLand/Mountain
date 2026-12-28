//! # LibraryMountain::Vine::Client::Dispatch::SendNotification: fire-and-forget notification
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>) -> Result<(),
//!   VineError>`: delegates to `Vine::Client::Dispatch::SendNotification::Fn`,
//!   which sends a notification with no response and no per-call timeout; with
//!   the `multiplexer` feature and `LAND_VINE_STREAMING=1` it tries the
//!   streaming multiplexer first and falls back to unary only for a safe
//!   delivery error; on success it publishes a frame on the Vine broadcast and
//!   updates connection metadata.
//! - `MUST NOT` send while the Vine client is marked shutting down.
//! - Refuses a shutdown send with `VineError::Delivery(NotSent)`, a method name
//!   outside 1..=128 bytes with `VineError::RPCError`, an oversized payload
//!   with `VineError::MessageTooLarge`, an unknown sidecar with
//!   `VineError::ClientNotConnected`, and an ambiguous stream error with
//!   `VineError::Delivery` (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - This wrapper adds no local validation, retry or logging; all behaviour and
//!   error text belong to the Vine crate.
//! - Does not wait for or report peer acknowledgement.

/// Sends a fire-and-forget notification through the canonical Vine client.
///
/// # Errors
///
/// Returns the `VineError` from `Vine::Client::Dispatch::SendNotification::Fn`:
/// shutdown (`Delivery(NotSent)`), invalid method length (`RPCError`),
/// oversized payload (`MessageTooLarge`), unknown sidecar
/// (`ClientNotConnected`) or an ambiguous stream error (`Delivery`).
pub async fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,
) -> Result<(), VineError> {

	Vine::Client::Dispatch::SendNotification::Fn(
		SideCarIdentifier,

		Method,

		Parameters,
	)
	.await
}

use serde_json::Value;

use Vine::Error::VineError::Enum as VineError;
