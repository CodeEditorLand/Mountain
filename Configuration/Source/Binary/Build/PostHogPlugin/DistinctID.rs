//! # Mountain::Binary::Build::PostHogPlugin::DistinctID: machine-stable distinct ID
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns `Constants::Seed::Const` when non-empty;
//!   otherwise returns `land-dev-<USER>` using `USER`, then `USERNAME`, then
//!   `unknown`.
//! - Refuses random per-process IDs: every call derives the same value from the
//!   compile-time seed or the OS user name.
//!
//! ## Limits
//!
//! - Does not read the runtime `Brand` environment variable; it uses the
//!   compile-time `Constants::Seed::Const` directly.
//! - No validation that the returned ID is non-empty beyond the seed check.

use crate::Binary::Build::PostHogPlugin::Constants;

/// Returns the machine-stable distinct ID for PostHog events.
pub fn Fn() -> String {
	if !Constants::Seed::Const.is_empty() {
		return Constants::Seed::Const.to_string();
	}

	let User = std::env::var("USER")
		.or_else(|_| std::env::var("USERNAME"))
		.unwrap_or_else(|_| "unknown".to_string());

	format!("land-dev-{}", User)
}
