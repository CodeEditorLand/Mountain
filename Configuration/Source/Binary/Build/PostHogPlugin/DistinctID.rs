//! # Mountain::Binary::Build::PostHogPlugin::DistinctID
//!
//! ## What this is
//!
//! Machine-stable distinct ID for the dev session: `Brand` env var wins when
//! populated (same value across every process in a dev run), otherwise falls
//! back to `land-dev-<USER>`.
//!
//! ## What it refuses
//!
//! - Random per-process IDs: deterministic by design.

use crate::Binary::Build::PostHogPlugin::Constants;

pub fn Fn() -> String {
	if !Constants::Seed::Const.is_empty() {
		return Constants::Seed::Const.to_string();
	}

	let User = std::env::var("USER")
		.or_else(|_| std::env::var("USERNAME"))
		.unwrap_or_else(|_| "unknown".to_string());

	format!("land-dev-{}", User)
}
