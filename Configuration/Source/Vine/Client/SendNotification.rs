//! # Mountain::Vine::Client::SendNotification
//!
//! ## What this is
//!
//! Fire-and-forget notification to a sidecar via `Vine::Client` (no response,
//! no per-call timeout): prefers the streaming multiplexer under
//! `LAND_VINE_STREAMING=1`, falls through to unary on failure, and fans out
//! via `PublishNotification` so broadcast subscribers observe the flow.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use serde_json::Value;
use ::Vine::Error::VineError;

/// Public entry point for this module.
pub async fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,
) -> Result<(), VineError> {
	::Vine::Client::SendNotification::Fn(SideCarIdentifier, Method, Parameters)
		.await
}
