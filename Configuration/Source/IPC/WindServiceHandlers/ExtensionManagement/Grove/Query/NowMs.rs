//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::NowMs: epoch milliseconds
//!
//! ## Contract
//!
//! - `Fn() -> u64`: epoch milliseconds.
//!
//! ## Limits
//!
//! - Returns `0` when the system clock is before the epoch.

/// Epoch milliseconds.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn()

-> u64 {

	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Delta| Delta.as_millis() as u64)
		.unwrap_or(0)
}

use std::time::{SystemTime, UNIX_EPOCH};
