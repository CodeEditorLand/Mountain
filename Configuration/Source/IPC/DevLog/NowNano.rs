//! # Mountain::IPC::DevLog::NowNano: wall-clock nanoseconds
//!
//! ## What this is
//!
//! Wall-clock nanoseconds since the UNIX epoch, used as the start tick for OTLP
//! spans and per-IPC latency measurements.
//!
//! ## What it refuses
//!
//! - Nothing at this level: returns `0` if the clock is before the epoch.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn Fn() -> u64 {
	M!(SystemTime::now()
		.duration_since(UNIX_EPOCH)
		|> Map(|Each| Each.as_nanos() as u64)
		|> Default)
}
