//! # LibraryMountain::Test::ReplSmoke::Support::Timeout: per-reply wait limit
//!
//! ## Contract
//!
//! - `Fn() -> Duration`: read/write timeout for each reply, from
//!   `LAND_REPL_TIMEOUT_MS` (default `5000`, clamped to `100..=600000`).
//!
//! ## Limits
//!
//! - Applies per read/write call on the client socket, not to a whole batch.

use std::time::Duration;

/// How long to wait for one reply line.
pub fn Fn() -> Duration {

	let Millis = std::env::var("LAND_REPL_TIMEOUT_MS")
		.ok()
		.and_then(|Each| Each.trim().parse::<u64>().ok())
		.unwrap_or(5000)
		.clamp(100, 600_000);

	Duration::from_millis(Millis)
}
