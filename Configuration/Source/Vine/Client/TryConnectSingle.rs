//! # Mountain::Vine::Client::TryConnectSingle
//!
//! ## What this is
//!
//! Single gRPC connection attempt without retry via
//! `Vine::Client::TryConnectSingle`: tunes h2 transport windows (4 MB stream /
//! 16 MB connection) for loopback-to-Cocoon traffic, stores the client in
//! `Shared::SIDECAR_CLIENTS` and, under `LAND_VINE_STREAMING=1`, also opens
//! the streaming multiplexer (failures logged and tolerated).
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use ::Vine::Error::VineError;

/// Public entry point for this module.
pub async fn Fn(
	SideCarIdentifier:&str,

	Endpoint:&str,
) -> Result<(), VineError> {
	::Vine::Client::TryConnectSingle::Fn(SideCarIdentifier, Endpoint).await
}
