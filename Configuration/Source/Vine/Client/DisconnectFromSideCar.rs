//! # Mountain::Vine::Client::DisconnectFromSideCar
//!
//! ## What this is
//!
//! Disconnects from a sidecar process, removing its entry from both the
//! connection pool and metadata tracker via `Vine::Client`.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use ::Vine::Error::VineError;

/// Public entry point for this module.
pub fn Fn(SideCarIdentifier:String) -> Result<(), VineError> {
	::Vine::Client::DisconnectFromSideCar::Fn(SideCarIdentifier)
}
