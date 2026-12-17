//! # Mountain::Vine::Client::SendRequest
//!
//! ## What this is
//!
//! Sends a request and awaits a response via `Vine::Client::SendRequest`:
//! validates method-name length and message size, prefers the streaming
//! multiplexer under `LAND_VINE_STREAMING=1` (falling through to unary except
//! on the authoritative streaming timeout), enforces a per-call timeout and
//! updates per-connection activity/failure metadata.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use serde_json::Value;
use ::Vine::Error::VineError;

/// Public entry point for this module.
pub async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, VineError> {
	::Vine::Client::SendRequest::Fn(
		SideCarIdentifier,
		Method,
		Parameters,
		TimeoutMilliseconds,
	)
	.await
}
