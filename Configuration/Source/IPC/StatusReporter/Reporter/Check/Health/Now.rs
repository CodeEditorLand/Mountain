//! # Check::Health::Now: the millisecond clock
//!
//! ## What this is
//!
//! Unix time in milliseconds, for `detected_at` stamps and the
//! last-health-check marker.
//!
//! ## What it refuses
//!
//! - A panic on a pre-epoch clock: an out-of-range duration reads as zero
//!   rather than aborting a health check.

use std::time::SystemTime;

use FactoryMacro::T;

pub(crate) fn Fn() -> u64 {
	T!(SystemTime::now()
		.duration_since(SystemTime::UNIX_EPOCH)
		|> Map(|Each| Each.as_millis() as u64)
		|> Default)
}
