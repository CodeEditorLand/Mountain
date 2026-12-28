//! # LibraryMountain::Vine::Client::Dispatch::SendRequest: request and await a reply
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <TimeoutMilliseconds>) ->
//!   Result<Value, VineError>`: delegates to
//!   `Vine::Client::Dispatch::SendRequest::Fn`, which validates the method name
//!   and message size, prefers the streaming multiplexer under
//!   `LAND_VINE_STREAMING=1`, falls back to unary only for
//!   `Delivery::NotAdmitted` / `Delivery::NotSent`, enforces a per-call
//!   deadline, and updates connection activity/failure metadata.
//! - `MUST` use `Client::Shared::Default::Const` when `<TimeoutMilliseconds>`
//!   is `0`.
//! - `MUST` match the response `request_identifier` and read the error arm
//!   before the result bytes.
//! - Refuses a send after `MarkShutdown` with `VineError::ClientNotConnected`,
//!   a bad method name with `VineError::RPCError`, an oversized payload with
//!   `VineError::MessageTooLarge`, a timeout with `VineError::RequestTimeout`,
//!   a mismatched id or non-JSON result with `Delivery::ProtocolViolation`, and
//!   a remote error with `Delivery::RemoteRefused` (mechanism: `Result` +
//!   `match`).
//!
//! ## Limits
//!
//! - This wrapper adds no local validation or logging and cannot be cancelled;
//!   `Vine::Client::Dispatch::SendRequest::Cancellable::Fn` is the cancellable
//!   entry.
//! - Does not retry a stream error that may have executed.

/// Sends a request through the canonical Vine client and awaits its reply.
///
/// # Errors
///
/// Returns the `VineError` from `Vine::Client::Dispatch::SendRequest::Fn`:
/// shutdown or unknown sidecar (`ClientNotConnected`), bad method name or
/// transport failure (`RPCError`), oversized payload (`MessageTooLarge`),
/// timeout (`RequestTimeout`), mismatched id, non-JSON result or remote error
/// (`Delivery`).
pub async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, VineError> {

	Vine::Client::Dispatch::SendRequest::Fn(
		SideCarIdentifier,

		Method,

		Parameters,

		TimeoutMilliseconds,
	)
	.await
}

use serde_json::Value;

use Vine::Error::VineError::Enum as VineError;
