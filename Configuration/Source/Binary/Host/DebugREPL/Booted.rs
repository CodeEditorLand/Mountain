//! # LibraryMountain::Binary::Host::DebugREPL::Booted: boot clock accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Instant`: process start time, initialized on first use.
//!
//! ## Limits
//!
//! - A `OnceLock`: the first caller primes the clock.

use std::sync::OnceLock;
use std::time::Instant;

/// Process start, for `uptime_ms`.
pub(in super::super) fn Fn() -> &'static Instant {
	static Booted:OnceLock<Instant> = OnceLock::new();

	Booted.get_or_init(Instant::now)
}
