//! # Mountain::Vine::Client::CheckSideCarHealth
//!
//! ## What this is
//!
//! Health check via `Vine::Client`: connection exists in the pool, last
//! activity is within `Client::Shared::Interval::Const`, and failure count is
//! below the retry threshold.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns `VineError` from the canonical Vine crate.

use ::Vine::Error::VineError;

/// Public entry point for this module.
pub fn Fn(SideCarIdentifier:&str) -> Result<bool, VineError> {
	::Vine::Client::CheckSideCarHealth::Fn(SideCarIdentifier)
}
