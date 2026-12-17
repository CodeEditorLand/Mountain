//! # Mountain::Vine::Client::ConnectToSideCar
//!
//! ## What this is
//!
//! Establishes a gRPC connection to a Cocoon sidecar with exponential
//! back-off retry via `Vine::Client::ConnectToSideCar`; on success initializes
//! the per-connection metadata tracked by `Shared::CONNECTION_METADATA`.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use ::Vine::Error::VineError;

/// Public entry point for this module.
pub async fn Fn(
	SideCarIdentifier:String,

	Address:String,
) -> Result<(), VineError> {
	::Vine::Client::ConnectToSideCar::Fn(SideCarIdentifier, Address).await
}
