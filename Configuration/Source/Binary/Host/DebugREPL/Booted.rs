//! # LibraryMountain::Binary::Host::DebugREPL::Booted: boot clock accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Hosted::Time::System_Clock::System_Clock`: boot clock, initialized on
//!   first use; `Uptime()` measures process uptime.
//!
//! ## Limits
//!
//! - A `OnceLock`: the first caller primes the clock.

/// Boot clock, for `uptime_ms`.
pub(in super::super) fn Fn() -> &'static Hosted::Time::System_Clock::System_Clock {
	static Booted: OnceLock<Hosted::Time::System_Clock::System_Clock> = OnceLock::new();

	Booted.get_or_init(Hosted::Time::System_Clock::System_Clock::New)
}

use std::sync::OnceLock;
