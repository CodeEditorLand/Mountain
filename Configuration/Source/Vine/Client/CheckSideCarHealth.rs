//! Health check: connection exists in the pool, last activity within
//! `crate::Client::Shared::Interval::Const`, and failure count below the retry
//! threshold.

use ::Vine::Error::VineError;

/// Public entry point for this module.
pub fn Fn(SideCarIdentifier:&str) -> Result<bool, VineError> {
	::Vine::Client::CheckSideCarHealth::Fn(SideCarIdentifier)
}
